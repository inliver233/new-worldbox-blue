# 03-worlds 附录（APPENDIX）

> 路径相对 `repos/03-worlds/`。本附录是 `REPORT.md` 的施工手册：字段表、常量表、公式/伪代码、端到端调用链、证据锚点索引、术语速查、未验证项。

## A. 核心数据结构字段表

### A.1 `TerrainCell`（`Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:51-238`，约 80,000 实例）

| 字段 | 类型 | 语义 | 容器/布局要点 |
|---|---|---|---|
| `Longitude` / `Latitude` | `int` | 网格坐标 | AoS 对象字段；`Position` 为 `WorldPosition` 值类型 |
| `Alpha` / `Beta` | `float` | `lat/Height*π`、`lon/Width*2π` | 球面噪声采样角 |
| `Height` / `Width` / `Area` / `MaxAreaPercent` | `float` | 格高/格宽（纬度收缩）/面积/相对赤道面积比 | `MaxArea = MaxWidth^2` 静态，`MaxWidth = Circumference/World.Width ≈ 100.19km`（`World.cs:494-496`） |
| `BaseAltitudeValue` / `BaseRainfallValue` / `BaseTemperatureValue` | `float` | 生成期 [0,1] 原始值 | 用于重算与读档重建 |
| `BaseRainfallOffset` / `BaseTemperatureOffset` | `float` | 编辑器/再生成偏移累积 | |
| `OriginalAltitude` / `Altitude` | `float` | 原海拔/当前海拔（河流侵蚀会改当前值） | 双份 |
| `OriginalTemperature` / `Temperature` | `float` | 同上 | 双份 |
| `Rainfall` | `float` | 当前年降雨 | |
| `_waterAccumulation`（属性 `WaterAccumulation`） | `float` | 累计水量；setter `Mathf.Min(Biome.MaxBiomeFlowingWater, value)` | `TerrainCell.cs:127-144` |
| `FlowingWater` | 只读属性 | `WaterAccumulation - Rainfall` | `:119-125` |
| `FeedingCells` | `Dictionary<TerrainCell, RiverBuffers>` | 上游→本格的水量/温度传输 | `RiverBuffers{DrainageTransfer, TemperatureTransfer, DirectionFactor}` `:101-109` |
| `RiverId` / `RiverLength` / `DrainageDone` / `TerrainAlteredBeforeDrainageRegen` | `int/float/bool/bool` | 河网根 ID（`lat*Width+lon`）、长度、流域完成标记 | |
| `Survivability` / `ForagingCapacity` / `BaseAccessibility` / `BaseArability` / `Hilliness` | `float` | 地形派生能力值（biome 加权/公式） | `:146-150` |
| `Accessibility` / `Arability` / `FarmlandPercentage` | `float` | 模拟期可变值（农耕/发现修改） | 修改带 `CellUpdateSubType.Terrain` |
| `PresentBiomeIds` / `BiomePresences` / `BiomeAbsPresences` | `List<string>` / `List<float>` / `List<float>` | 下标对齐的并行列表 | 下标遍历提速 |
| `_biomePresences` | `Dictionary<string,float>` | 按 id 查询的缓存 | `:236-237`、`:1006-1018` |
| `PresentLayerIds` / `LayerData` / `_layerData` | `List<string>` / `List<CellLayerData>` / `Dictionary<string,CellLayerData>` | 图层值、偏移 | `CellLayerData` 定义于 `CellLayerData.cs` |
| `Group` | `CellGroup` | 本格人口组（0/1） | 双向：`CellGroup.Cell` |
| `Region` / `EncompassingTerritory` / `TerritoryToAddTo` | `Region/Territory/Territory` | 所属区域/领土/待加入领土 | |
| `PolityProminences` | `List<PolityProminence>` | 缓存本格所有 prominence（占用估计用） | `:230-231`；`TryReset...` 同步 |
| `Neighbors` / `NonDiagonalNeighbors` / `NeighborList` / `DirectionList` / `NeighborDistances` | `Dictionary<Direction,TerrainCell>` ×3 / `List<TerrainCell>` / `List<Direction>` | 8 邻接 + 4 邻接 + 方向表 | `:224-228`；重复存储换遍历速度 |
| `RainfallDependentCells` | `List<TerrainCell>` | 依赖本格海拔的“下风”格 | 编辑器局部重算用 |
| `CrossingRoutes` / `HasCrossingRoutes` | `List<Route>` / `bool` | 路径显示 | |
| `NeighborhoodWaterBiomePresence` | `float`（懒缓存 `_neighborhoodWaterBiomePresence`） | 本格+8 邻水 biome 占比和 | `:180-197` |
| `IsPartOfCoastline` / `IsAllWater` / `WaterBiomePresence` | `bool/bool/float` | 海岸/全水/水占比 | `IsAllWater => WaterBiomePresence >= 1` `:199` |

### A.2 `CellGroup`（`Assets/Scripts/WorldEngine/Groups/CellGroup.cs:7-330`）

| 字段 | 类型 | 语义 | 备注 |
|---|---|---|---|
| `Id`（`Identifiable`） | `Identifier` | `InitDate:D19:idSuffix` | 由 `Cell.GenerateInitId()` 派生（`TerrainCell.cs:785-792`） |
| `ExactPopulation` / `PreviousExactPopulation` | `float` | 连续人口 / 本轮更新前值 | `TODO: Get rid of 'float' population values` |
| `OptimalPopulation` | `int` | 本轮承载量（`Cell.EstimateOptimalPopulation(Culture)`） | `:66`、`:1121` |
| `LastUpdateDate` / `NextUpdateDate` / `UpdateEventSpawnDate` | `long` | 调度日期 | 持久化以便读档重建事件 |
| `Cell` | `TerrainCell` | 所在格 | `[XmlIgnore]`，读档用坐标绑定 |
| `Culture` | `CellCulture` | 本格文化（偏好/活动/技能/知识/发现） | 序列化 |
| `_polityProminences` / `PolityProminences` | `Dictionary<Identifier,PolityProminence>` / `List<PolityProminence>` | 运行时字典/存档列表 | `Synchronize` 转换并保序（`:3520-3546`） |
| `TotalPolityProminenceValueFloat` | `float` | Σ prominence（≤1，`RoundToSixDecimals`） | 属性 setter 夹 `Clamp01`/`RoundToSixDecimals` |
| `HighestPolityProminence` | `PolityProminence` | 最强政体影响 | 语言切换比较对象 |
| `FactionCores` / `FactionCoreIds` | `Dictionary<Identifier,Faction>` / `List<Identifier>` | 以本格为核心格的派系 | 读档时重建 |
| `Neighbors` | `Dictionary<Direction, CellGroup>` | 邻格有人的组 | `InitializeNeighbors` 双向添加（`:386-404`）；`NeighborGroups` 固定顺序遍历（`:406-430`） |
| `MigrationTagged` / `HasMigrationEvent` / `MigrationEventDate` / `MigrationEventSpawnDate` / `MigrationTargetLongitude` / `MigrationTargetLatitude` / `MigrationEventDirectionInt` / `MigrationEventTypeInt` / `MigrationProminencePercent` / `MigratingPopPolId` | 标量 | 迁徙持久化字段（瞬态 `MigratePopulationEvent` 的存档替身） | `:80-116`、`:3670-3687` |
| `HasTribeFormationEvent` / `TribeFormationEventDate` | `bool/long` | 部落形成事件持久化 | `:95-98`、`:3689-3696` |
| `SeaTravelFactor` / `SeaMigrationRoute` | `float` / `Route` | 海运能力/航线 | 仅 `Consolidated` 路线存盘 |
| `LastPopulationMigration` | `MigratingPopulationSnapshot` | 最近迁入快照（UI 显示） | |
| `_flags` / `_properties` / `_propertiesToAquire` / `_propertiesToLose` | `HashSet<string>`×4 | Mod 标记（如 `can_form_tribe`）与属性（双缓冲） | `UpdateProperties` 提交（`:1011-1025`） |
| `_deferredEffects` | `List<Effect>` | 延迟效果 | `ExecuteDeferredEffects`（`:1001-1009`） |
| `_polityPromDeltas` / `_unorgBandsPromDelta` | `Dictionary<Polity,float>` / `float` | 本轮 prominence delta | `AddPolityProminenceValueDelta`（`:2856-2901`） |
| `_generatorsToTestAssignmentFor` | `HashSet<ICellGroupEventGenerator>` | 待测试事件生成器 | `TryAssignEvents`（`:671-679`） |

### A.3 `Culture` 家族（`Culture.cs:10-80`、`CellCulture.cs`、`PolityCulture.cs`、`FactionCulture.cs`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `Preferences` / `_preferences` | `List<CulturalPreference>` / `Dictionary<string,CulturalPreference>` | 偏好（authority/cohesion/isolation/aggression） |
| `Activities` / `_activities` | `List<CulturalActivity>` / `Dictionary<string,CulturalActivity>` | 活动（farming/foraging/fishing）与 `Contribution` |
| `Skills` / `_skills` | `List<CulturalSkill>` / `Dictionary<string,CulturalSkill>` | 技能（biome `_survival`、`seafaring`）与 `AdaptationLevel` |
| `Knowledges` / `_knowledges` | `List<CulturalKnowledge>` / `Dictionary<string,CulturalKnowledge>` | 知识（shipbuilding/agriculture/social_organization） |
| `DiscoveryIds` / `Discoveries` | `List<string>` / `Dictionary<string,IDiscovery>` | 发现 |
| `LanguageId` / `Language` | `Identifier` / `Language` | 文化语言（语言绑定在 Culture 上） |
| `_aggressionPreference` / `_isolationPreference` | `CulturalPreference` | 性能硬引用缓存（`Culture.cs:39-42`） |
| `CellCultural*` 的 `_newValue`、`_preferencesToAcquire`、`_activitiesToPerform`、`_skillsToLearn`、`_knowledgesToLearn`、`_discoveriesToFind`、`_knowledgeLimits` | 双缓冲/待提交集合 | `CellCulture.cs:14-27` |

### A.4 `Polity` / `Faction` / `PolityProminence`

| 类.字段 | 类型 | 语义 |
|---|---|---|
| `Polity.Info` | `PolityInfo` | Id/Name/TypeStr/FormationDate（`PolityInfo.cs:9-30`） |
| `Polity.CoreGroup` / `CoreGroupId` | `CellGroup` / `Identifier` | 核心格 |
| `Polity.CoreRegions` | `HashSet<Region>` | 核心区域（迁移被限制在其中，`changelog.md:17`；`TerrainCell.cs:651-682`） |
| `Polity.Groups` / `ProminenceClusters` / `FactionIds` | `Dictionary<Identifier,CellGroup>` / `List<PolityProminenceCluster>` / `List<Identifier>` | 组/簇/派系 |
| `Polity.Culture` / `Territory` / `DominantFaction` | `PolityCulture` / `Territory` / `Faction` | 聚合文化/领土/主导派系 |
| `Polity.TotalPopulation_Internal` / `TotalAdministrativeCost_Internal` / `ProminenceArea_Internal` / `CoreRegionSaturation_Internal` | `float` | 普查缓存（`RunCensus`，`Polity.cs:921-969`） |
| `Faction.InfluenceInternal` | `float` | 派系影响力（setter 触发政体更新，`Faction.cs:48-67`） |
| `Faction.Relationships` / `_relationships` | `List<FactionRelationship>` / `Dictionary<Identifier,FactionRelationship>` | 关系值 |
| `Faction.EventDataList` / `_events` | `List<FactionEventData>` / `Dictionary<long,FactionEvent>` | 派系事件（按 TypeId） |
| `Faction.LastLeader` / `_currentLeader` | `Agent` / `DatedValue<Agent>` | 领袖（懒更新，`Faction.cs:145-152`） |
| `Faction._administrativeLoad` | `DatedValue<float>` | 行政负载（懒算，`Clan.CalculateAdministrativeLoad`） |
| `PolityProminence.Value` / `FactionCoreDistance` / `PolityCoreDistance` / `ClosestFactionId` / `PolityId` / `Group` / `Cluster` / `NeighborProminences` | 标量/引用 | 影响力模型（`PolityProminence.cs:12-105`） |
| `PolityProminenceCluster.MaxSize=50` / `MinSplitSize=25` / `TotalAdministrativeCost` / `TotalPopulation` / `ProminenceArea` / `ProminenceIds` | 常量/字段 | 区域簇与普查（`PolityProminenceCluster.cs:11-50`） |

## B. 关键常量与参数表

| 常量/参数 | 值 | 位置 | 含义/触发点 |
|---|---|---|---|
| `World.YearLength` | 365 | `World.cs:29` | 一年天数；所有时间以天计 |
| `World.MaxSupportedDate` | `long.MaxValue` | `World.cs:27` | 日期上限 |
| `World.MaxPossibleTimeToSkip` | `int.MaxValue/10` | `World.cs:31` | 最大跳日跨度 |
| `World.Circumference` | 40075 km | `World.cs:33` | 球周长 |
| `World.NumContinents` | 15 | `World.cs:36` | 大陆数 |
| `ContinentBaseWidthFactor` / min / max | 1.1 / 6.27 / 9.57 | `World.cs:38-40` | 大陆椭圆尺寸 |
| `DefaultAltitudeScale` | 0.75 | `World.cs:42` | 海拔缩放 |
| `AvgPossibleRainfall` / `AvgPossibleTemperature` | 990 / 13.7 | `World.cs:43-44` | 雨/温偏移基准 |
| `DefaultRiverStrength` | 0.50 | `World.cs:45` | 河流保水系数 |
| `MinPossibleAltitude` / `MaxPossibleAltitude` | −15000 / 15000 | `World.cs:47-48` | 海拔范围（米） |
| `MinPossibleRainfall` / `MaxPossibleRainfall` | −990 / 13000 | `World.cs:50-51` | 降雨范围 |
| `MinPossibleTemperature` / `MaxPossibleTemperature` | −63.7 / 43.7 | `World.cs:53-54` | 温度范围 |
| `OceanDispersalFactor` / `MinOceanDispersal` | 0.25 / 50 | `World.cs:56-57` | 入海水损失 |
| `WaterErosionFactor` | 600 | `World.cs:58` | 侵蚀强度 |
| `HeightToRainfallConversionFactor` | 1000 | `World.cs:59` | 高度→雨量换算 |
| `MinRiverFlow` | 20 | `World.cs:61` | 最小成河流量 |
| `StartPopulationDensity` | 0.5 | `World.cs:63` | 初始人口密度 |
| `MinStartingPopulation` / `MaxStartingPopulation` | 100 / 100000 | `World.cs:65-66` | 初始人群范围 |
| `MinSurvivabilityForRandomGroupPlacement` | 0.15 | `World.cs:68` | 随机放置人群的最低生存度 |
| `TerrainGenerationSteps` | 9 | `World.cs:70` | 生成进度分 9 步 |
| `Manager.WorldWidth` / `WorldHeight` | 400 / 200 | `Manager.cs:160-161` | 网格尺寸 |
| `Manager.PosIdOffset` | `long.MaxValue/(W*H)` | `Manager.cs:162` | 位置 ID 偏移基数 |
| `Manager.PixelToCellRatio` | 4 | `Manager.cs:221` | 贴图 4 像素/格（1600×800） |
| `Manager.MaxEditorBrushRadius` / `MinEditorBrushRadius` | 25 / 1 | `Manager.cs:176-177` | 画笔半径 |
| `Manager.AutoSaveInterval` / `RealWorldAutoSaveInterval` | 365,000,000 天（100 万年）/ 600 秒 | `Manager.cs:181-182` | 自动存档 |
| `GuiManagerScript.MaxDeltaTimeIterations` | 0.02f 秒 | `GuiManagerScript.cs:24` | 每帧模拟实时预算 |
| `_maxAccTime` | 1.0f 秒 | `GuiManagerScript.cs:313` | 模拟周期/累计时间上限 |
| `Speed.Levels` | 1、7、30、365、3650、36500、365000 天/秒、Unlimited | `Speed.cs:58-70` | 速度档位 |
| `CellGroup.QuarterGenSpan` / `GenerationSpan` | 1825 / 7300 天（20 年） | `CellGroup.cs:13-14` | 代际时间基准 |
| `CellGroup.MaxUpdateSpan` / `MaxUpdateSpanFactor` | `GenerationSpan*8000` / 8000 | `CellGroup.cs:16-18` | 最大更新跨度 |
| `NaturalBirthRate` / `NaturalDeathRate` / `NaturalGrowthRate` | 0.105 / 0.03 / 0.075 | `CellGroup.cs:20-24` | 人口模型 |
| `CellGroup.SeaTravelBaseFactor` | 25 | `CellGroup.cs:26` | 海上旅行基准 |
| `CellGroup.MinProminencePopulation` | 2 | `CellGroup.cs:28` | 迁移最小 prominence 人口 |
| `Polity.TimeEffectConstant` | `GenerationSpan*2500` | `Polity.cs:17` | prominence 变化时间常数（≈50,000 年） |
| `Polity.CoreDistanceEffectConstant` | 10000 | `Polity.cs:18` | prominence 核心距离衰减 |
| `Tribe.MinPopulationForTribeCore` | 500 | `Tribe.cs:10` | 部落形成最低人口 |
| `Tribe.BaseCoreProminence` | 0.5 | `Tribe.cs:17` | 新部落核心初始 prominence |
| `Clan.LeadershipAvgSpan` / `MinClanLeaderStartAge` / `MaxClanLeaderStartAge` | 20 年 / 16 年 / 50 年 | `Clan.cs:20-22` | 领袖任期/起始年龄 |
| `Clan.MinSocialOrganizationValue` | 6 | `Clan.cs:24` | 部落形成社会知识门槛 |
| `Clan.MinCorePopulation` / `MinCorePolityProminence` / `MinCoreDistance` | 500 / 0.3 / 1000 | `Clan.cs:26-28` | 派系核心条件 |
| `Agent.MaxLifespan` | 40151 天（≈110 年） | `Agent.cs:30` | 领袖寿命上限 |
| `Agent.MinAttributeValue` / `AttributeGenMax` | 3 / 18 | `Agent.cs:20-22` | 属性范围 |
| `TerrainCell.PopulationForagingConstant/FarmingConstant/FishingConstant` | 10 / 5 / 1 | `TerrainCell.cs:70-72` | 人口承载系数 |
| `TerrainCell.HillinessSlopeFactor` | 0.01 | `TerrainCell.cs:76` | 起伏度缩放 |
| `CellCulturalPreference.TimeEffectConstant` / `MaxChangeDelta` | `GenerationSpan*500` / 0.2 | `CellCulturalPreference.cs:9,14` | 偏好演化 |
| `CellCulturalActivity.TimeEffectConstant` / `MaxChangeDelta` | `GenerationSpan*500` / 0.2 | `CellCulturalActivity.cs:9,14` | 活动演化 |
| `BiomeSurvivalSkill.TimeEffectConstant` | `GenerationSpan*1500` | `BiomeSurvivalSkill.cs:9` | 生存技能 |
| `SeafaringSkill.TimeEffectConstant` | `GenerationSpan*500` | `SeafaringSkill.cs:10` | 航海技能 |
| `AgricultureKnowledge.TimeEffectConstant` / `TerrainFactorModifier` / `MinAccesibility` | `GenerationSpan*2000` / 1.5 / 0.2 | `AgricultureKnowledge.cs:18-20` | 农业知识 |
| `SocialOrganizationKnowledge.BaseLimit` / `PopulationDensityModifier` | 15 / 100000 | `SocialOrganizationKnowledge.cs:18,21` | 社会知识 |
| `ShipbuildingKnowledge.BaseLimit` / `NeighborhoodSeaPresenceModifier` | 1 / 1.5 | `ShipbuildingKnowledge.cs:15-18` | 造船知识 |
| `KnowledgeLimit.MinLimitValue` / `MaxLimitValue` | 1 / 10000 | `KnowledgeLimit.cs:3-4` | 知识上限 |
| `EventGenerator.StartUId` | `PlantCultivationDiscoveryEventId+1` = 601 | `EventGenerator.cs:87` | Mod 事件 UId 起点 |
| `Discovery033.EventTimeToTrigger` | 来自 JSON（如 `life` 值） | `Discovery033.cs:99`、`:214-245` | 发现随机延迟 |
| `TribeFormationEvent.DateSpanFactorConstant` | `GenerationSpan*100` | `TribeFormationEvent.cs:11-13` | 部落形成延迟 |
| `BiomeCellRegionBuilder.MinAreaSize/MinClosedness/MaxEnclosedRectArea/BaseMaxAltitudeDifference` | 8 / 0.5 / 125 / 1000 | `BiomeCellRegionBuilder.cs:7-13` | 区域生成 |
| `PolityProminenceCluster.MaxSize/MinSplitSize` | 50 / 25 | `PolityProminenceCluster.cs:11-12` | 簇分裂 |
| `Route.CoastPreferenceIncrement` | 400 | `Route.cs:43` | 沿海路径偏好 |
| `PerlinNoise.MaxPermutationValue` | 16777216（2^24） | `PerlinNoise.cs:6` | 局部随机上界 |
| `ManagerTask.SleepTime` | 100 ms | `ManagerTask.cs:20/68` | 主线程等待自旋 |
| `SaveLoadTest.MaxIterationsPerUpdate` / `MaxTimePerUpdate` | 500 / 0.1f 秒 | `SaveLoadTest.cs:31-34` | 测试步进 |

## C. 核心算法伪代码/公式（≥3 段）

### C.1 山脉/海拔合成（海拔生成）

```
// World.cs:3243-3350；噪声 GetRandomNoiseFromPolarCoordinates(α,β,radius,offset) = Perlin3D(cart(α,β,r)+offset)
radii = [0.75, 8, 4, 8, 16, 64, 128, 1.5, 0.5]
v1..v9 = noise(radius_i, offset_i)
v8 = v8*1.5 + 0.25
A  = GetContinentModifier(lon, lat)                      // 15 个大陆椭圆的平滑混合
A  = lerp(A, v3, 0.22*v8); A = lerp(A, v4, 0.15*v8); Aa = lerp(A, v5, 0.10*v8)
Aa = lerp(Aa, v6, 0.03*v8); Aa = lerp(Aa, v7, 0.005*v8)
C  = lerp(lerp(lerp(v1, v9, 0.5*v8), v2, 0.04*v8), v3, 0.02*v8)
Ca = max( ridge(C, Aa, width=40, div=40, offset=0,   length=0.8),
          ridge(C, Aa, width=4,  div=40, offset=0,   length=0.8) *0.2 混合,
          ridge(C, Aa, width=40, div=40, offset=+15, length=0.2),
          ridge(C, Aa, width=40, div=40, offset=-15, length=0.2) ... )
// ridge(noise, filter, w, d, baseOffset=0, lengthFactor=1):
//   filter' = filter*(2-lengthFactor)-lengthFactor; s = 2*noise-1; value=Σ_{i=1..5} exp(-(s*w + (i-3)*2*w/d + 40*baseOffset/d)^2) * fi
B  = lerp(Aa, C, 0.35*v8); Be = lerp(ErodeNoise(B,25,10), 0.5, 0.5)   // ErodeNoise = 1/(1+exp(-(2B-1)*25+10))
D  = lerp(C, Be, 0.68); D = lerp(D, v5, 0.1*C); D = lerp(D, v6, 0.03*C); D = lerp(D, v7, 0.005*C)
altitude = clamp(((D*30000) - 15000) * AltitudeScale - SeaLevelOffset, -15000-SeaLevelOffset, 15000-SeaLevelOffset)
```

### C.2 降雨（雨影近似）

```
// World.cs:3642-3725；输入 cell 的 α, β
l1 = α + ((noise(r=2,A) 与 noise(r=16,B) 混合) *2 -1) * 0.15π       // 摆动纬度
latMod1 = sin(l1); latMod2 = -sin(l1)*sin(3*l1); latMod3 = -sin(6*l1)
// 5 个经向“上游”格（沿 latMod2 偏移 Width/{40,30,20,10,5}）+ 1 个同经度南北偏移格（latMod3*Height/20）
altMod = (alt(cell) - 0.7*alt(off1) - 0.6*alt(off2) - 0.5*alt(off3)
         - 0.4*alt(off4) - 0.3*alt(off5) - 0.2*alt(off6)
         + 15000*0.17*v2 - 0.25*alt(cell)) / 15000
tempFactor = clamp01((T + 15) / (MinPossibleTemperature + 15))
rain = max( lerp(|latMod2|, altMod, 0.95), tempFactor*0.1 )
rainfall = lerp(MinPossibleRainfall, MaxPossibleRainfall, rain)       // CalculateRainfall
```

### C.3 排水/河流/侵蚀

```
// World.cs:4130-4241, 3927-4082, 4264-4277
heap = MaxHeap by OriginalAltitude; for all non-sea cells with water>0 and no higher wet neighbor: push
while heap not empty:
    cell = pop; cell.UpdateDrainage()            // WaterAccumulation += Rainfall, clamp MaxBiomeFlowingWater
    if WaterAccumulation < MinRiverFlow(20): mark done; continue
    total = Σ_{n∈8-neighbors} max(0, alt(cell)-alt(n))^2.5
    if total == 0:                                // 洼地
        best = argmin_n channelledAlt(n, cell, depth=5)   // 受限 Dijkstra/最佳优先，Lerp(min(alt_src,alt_tgt), lowest, 1/depth)
        total = max(0, alt(cell)-channelledAlt(best))^2.5
    for n with diff>0:
        pct = diff^2.5 / total
        transfer = WaterAccumulation * pct
        loss = n 在海平面以下 ? max(transfer*0.25, 50) : transfer - (min(1500*RiverStrength, transfer) + max(0, transfer-1500*RiverStrength)*RiverStrength)
        n.altitude = min(n.altitude, max(0,n.altitude)); n.FeedingCells[cell] = ...
        入堆 n（若未在队列）
for each cell: if WaterAccumulation>0:
    altitude -= 600 * (W/(W + 0.2*13000)) * (0.2 + 13000/(Rainfall^2 + 13000))
```

### C.4 人口承载量与增长

```
// TerrainCell.EstimatePopulationCapacity (TerrainCell.cs:390-447)
foraging  = contribution(foraging)  * 10 * Area * Σ_b presence_b * b.foragingCapacity * (skill_b ? skillValue_b : 0)
farming   = contribution(farming)   * 5  * Area * FarmlandPercentage * AgricultureKnowledgeValue
fishing   = contribution(fishing)   * 1  * Area * ((0.5*Shipbuilding + 0.5) * NeighborhoodWaterBiomePresence)
survFactor = clamp01((survivability - 0.25) / 0.75)
capacity  = (foraging + farming + fishing) * survFactor * (0.25 + 0.75*Accessibility)

// CellGroup.PopulationAfterTime(dt) (CellGroup.cs:2393-2476)
r = 0.075; G = 7300 天; tf = r*dt/G
if P < Popt: P' = Popt * (1 - (1 - P/Popt)^(2^tf))
if P > Popt: P' = Popt + (P - Popt) * exp(-5*tf)
```

### C.5 自适应更新周期

```
// CellGroup.CalculateNextUpdateDate (CellGroup.cs:2265-2391)
randomFactor  = 1 - rand(CELL_GROUP_CALCULATE_NEXT_UPDATE)^4
migrationF    = (1 - CalculateOverallMigrationPressure())^4
circumFactor  = min(migrationF, Culture.MinimumSkillAdaptationLevel(), Culture.MinimumKnowledgeProgressLevel())
popFactor     = min(OptimalPopulation / (0.0001 + |OptimalPopulation - Population|), MaxUpdateSpanFactor)
promFactor    = min(1 - TotalPolityProminenceValue (若 <1 则取), min over polities prominence.Value, 下限 1e-5)
span = QuarterGenSpan + ceil(100*GenerationSpan * randomFactor * circumFactor * popFactor * promFactor)
NextUpdateDate = CurrentDate + clamp(span, QuarterGenSpan, MaxUpdateSpan)
```

### C.6 决策自动求值

```
// ModDecision.AutoEvaluate (ModDecision.cs:191-294)
total = 0
for option in Options:
    if option.AllowedGuide != Player and option.CanShow():
        w = option.Weight ? option.Weight.Value : 1
        assert w >= 0
    else w = 0
    total += w; prefix[i] = total
assert total > 0
roll = rng(IdHash) * total
pick first i with prefix[i] >= roll
foreach effect in option.Effects: effect.Result.Apply()
```

### C.7 文化属性（偏好/活动通用）

```
// CellCulturalPreference.Update (CellCulturalPreference.cs:78-102)
raid = 1 - 2*rng(PREFERENCE_UPDATE + RngOffset)        // [-1,1]
target = raid>0 ? Value + (1-Value)*0.2*raid : Value - (0-Value)*0.2*raid
_newValue = Value*(1 - te) + target*te,   te = timeSpan/(timeSpan + GenerationSpan*500)
// 政体影响 (104-125)
_newValue += (polityPref.Value - _newValue) * prominence.Value * te * rng(PREFERENCE_POLITY_PROMINENCE + RngOffset + hash(polity))
// PostUpdate: Value = clamp01(_newValue)
```

## D. 端到端调用链（≥1 条）

**场景：一个政体人口通过迁徙占领邻格，并最终反映到地图与存档。**

1. **时间推进**：玩家速度档（`Speed.Levels`，`Speed.cs:58-70`）→ `GuiManagerScript.Update`（`:555`）→ `Manager.ExecuteTasks(100)`（`:610`）→ `simulationRunning` 分支（`:685`）→ `while` 调 `world.EvaluateEventsToHappen()`（`World.cs:1347`）→ `TryResolvePendingDecisions()`（`GuiManagerScript.cs:2654`）→ `world.Update()`（`World.cs:1498`）。
2. **事件触发（来源格更新事件）**：`BinaryTree.RemoveLeftmost()` 取出 `UpdateCellGroupEvent`（`UpdateCellGroupEvent.cs:20-23`）→ `Trigger()` → `World.AddGroupToUpdate(group)`（`World.cs:1791`）→ 同一/下一轮 `World.Update` 的 `UpdateGroups()` 调 `CellGroup.Update()`（`CellGroup.cs:1706-1771`）：`UpdatePopulation(timeSpan)` → `Culture.Update(timeSpan)` → `UpdatePolityProminences`（`EvaluateAcculturation`，`:1919-2006`）→ `UpdateProminenceCulturalProperties` → `PolityUpdateEffects`（`Polity.GroupUpdateEffects` 产生 prominence delta，`Polity.cs:1347-1396`）→ `UpdateSeaTravelFactor`。
3. **安排迁徙**：`World.SetNextGroupUpdates()`（`World.cs:1109-1117`）→ `group.SetupForNextUpdate()`（`CellGroup.cs:1112-1171`）：`OptimalPopulation = Cell.EstimateOptimalPopulation(Culture)`（`TerrainCell.cs:449`）→ `ConsiderLandMigration()`（`:1345`）/`ConsiderSeaMigration()`（`:1442`）→ `CalculateMigrationChance(targetCell, out targetValue, polity)`（`:1329`）→ `targetCell.CalculateRelativeMigrationValue(this, polity)`（`TerrainCell.cs:632-698`）→ `CalculateProminencePercentToMigrate`（`:1543`）→ 旅行时间 `travelTime` → `SetPopulationMigrationEvent(...)`（`:1575-1618`）创建 `MigratePopulationEvent` 并 `World.InsertEventToHappen`（`World.cs:1701`）→ 再 `CalculateNextUpdateDate()`（`:2265`）→ `NextUpdateDate`；`UpdateEvent.Reset(NextUpdateDate)` 并再次入树（`:1151-1162`）。
4. **到达触发**：未来某轮 `EvaluateEventsToHappen` 弹出 `MigratePopulationEvent` → `CanTrigger()`（`MigratePopulationEvent.cs:95-148`）重算 `_population`/`ProminencePercent` → `Trigger()`（`:150-172`）→ `Group.SetMigratingPopulation(...)`（`CellGroup.cs:507-542`）→ 创建 `MigratingPolityPopulation`（`MigratingPolityPopulation.cs`）并 `World.AddMigratingPopulation(migPop)`（`World.cs:1729-1753`，把源组与目标组加入 `_groupsToUpdate`）。
5. **落地（同轮或下一轮 `World.Update` 开头）**：`World.MigratePopulations()`（`World.cs:1059-1072`）：对每个 `SplitFromSourceGroup()`（`MigratingPopulation.cs:142-156`）：`Culture = CreateMigratingCulture()`（`MigratingPolityPopulation.cs:95-108`：`BufferCulture` + `MergeCulture(polityCulture, isolationPreference)`）→ `ApplyProminenceChanges()`（`:86-93`：`SourceGroup.Culture.UnmergeCulture(Culture, ProminencePercent)` + `SourceGroup.AddPolityProminenceValueDelta(Polity, -_prominenceValueDelta)`）→ `SourceGroup.ChangePopulation(-Population)`；再对每个 `MoveToCell()`（`MigratingPopulation.cs:171-202`）：目标格有组则 `MergeIntoGroup`（`MigratingPolityPopulation.cs:110-139`：`percentage = Population/(target.Population+Population)`、`targetGroup.ChangePopulation`、`targetGroup.Culture.MergeCulture(Culture, percentage)`、`targetGroup.AddPolityProminenceValueDelta(Polity, percentage, true)`、`TriggerInterference()`）；无组则 `CreateGroupOnTarget()`→`new CellGroup(this)`（`CellGroup.cs:301-315`，带上迁移文化并按 `MigratingPolityPopulation` 加初始 prominence）→ `World.AddGroup`（`World.cs:1755`）。
6. **状态提交与传播**：`World.PostUpdateGroups_BeforePolityUpdates()`（`World.cs:1074-1089`）→ 每个更新组 `PostUpdate_BeforePolityUpdates_Step1()`（`CellGroup.cs:1030-1059`）：`UpdateTerrainAttributes`/`UpdateTerrainFarmlandPercentage`/`Culture.PostUpdate()`/`UpdateProperties`/`SetFactionUpdates`/`SetPolityUpdates`/`PostUpdatePolityProminences()`（`:2675` → `CalculateNewPolityProminenceValues`（`:3094`）→ `NormalizeProminenceValues`（`:3052`））/`PostUpdateProminenceCulturalProperties`（语言切换 `CellCulture.cs:493-509`）→ Step2 `PostUpdateProminences`（`:1065-1073`）→ `World.UpdateTerritories()`（`:1235-1259`：`Territory.RemoveCells/AddCells/Update`，`Territory.cs:235/250/391`）→ `SetNextGroupUpdates` → `World.UpdatePolities()`（`:1223-1233` → `Polity.Update` `Polity.cs:870-917` → `Culture.Update` `PolityCulture.cs:86`）→ `PostUpdateGroups_AfterPolityUpdates`（`:1119-1141`）→ `World.UpdateTerritories()` 再跑一次（`:1594`）→ `CalculateProminenceDistancesToCores`（`:1001-1054`）→ 日期跳跃 `CurrentDate = _dateToSkipTo`（`:1672-1674`）。
7. **渲染**：`CellGroup.SetupForNextUpdate` 与 `PostUpdate...` 中调用 `Manager.AddUpdatedCell(cell, CellUpdateType.Group, CellUpdateSubType.PopulationAndCulture)`（`CellGroup.cs:1167`、`Manager.cs:1175`）以及 `Polity.Update` 的 `Manager.AddUpdatedCells(Territory, ...)`（`Polity.cs:914`、`Manager.cs:1198`）→ 帧末 `GuiManagerScript.Update` 调 `Manager.GenerateTextures(...)`/`Manager.UpdateTextures()`（`Manager.cs:2624-2661`）只重算 `UpdatedCells/TerrainUpdatedCells/HighlightedCells` 的 `Color32[]` → `MapScript.RefreshTexture()`（`MapScript.cs:107-132`）绑定到 `RawImage`/材质；3D 时 `PlanetScript.RefreshTexture()`。
8. **存档**：玩家/自动存档调 `Manager.SaveWorldAsync(path)`（`Manager.cs:1549-1580`）→ `ThreadPool` 中 `SaveWorld(path)`（`:1537-1547`）→ `World.Synchronize()`（`World.cs:618-723`）：折叠 `EventsToHappen`/`CellGroups`（含新组的 culture、prominence、migration 持久字段、`PolityInfos`、`FactionInfos`、`RegionInfos`、`Languages`、`TerrainCellAlterationList`、`EventMessageIds`）→ `XmlSerializer.Serialize` → 回到主线程 `PerformingAsyncTask=false`。读档时 `LoadWorld`（`:1599-1668`）反向执行并 `World.FinalizeLoad`（`World.cs:2350-2514`）重建所有引用与事件。
9. **附：消息/决策链**（若迁移导致新部落/新发现）：`CellGroupPostUpdate`/`DiscoveryEvent` → `World.AddEventMessage`（`World.cs:2272`）→ `GuiManagerScript.Update` 的 `while (EventMessagesLeftToShow()>0) ShowEventMessage(...)`（`:749-752`、`:1416-1454`）→ `EventPanelScript.AddEventMessage`（`EventPanelScript.cs:11-25`）→ 10 秒淡出（`EventMessagePanelScript.cs:15-47`）。

## E. 证据锚点索引（符号 + 路径:行号）

| # | 符号/主题 | 路径:行号 |
|---|---|---|
| 1 | `World.YearLength` | `Assets/Scripts/WorldEngine/World.cs:29` |
| 2 | `World.NumContinents` | `Assets/Scripts/WorldEngine/World.cs:36` |
| 3 | `World.TerrainGenerationSteps` | `Assets/Scripts/WorldEngine/World.cs:70` |
| 4 | `World._eventsToHappen`（`BinaryTree<long, WorldEvent>`） | `Assets/Scripts/WorldEngine/World.cs:290` |
| 5 | `World.Synchronize()` | `Assets/Scripts/WorldEngine/World.cs:618` |
| 6 | `World.SetMaxTimeToSkip(long)` | `Assets/Scripts/WorldEngine/World.cs:894` |
| 7 | `World.EvaluateEventsToHappen()` | `Assets/Scripts/WorldEngine/World.cs:1347` |
| 8 | `World.Update()` | `Assets/Scripts/WorldEngine/World.cs:1498` |
| 9 | `World.InsertEventToHappen(WorldEvent)` | `Assets/Scripts/WorldEngine/World.cs:1701` |
| 10 | `World.AddEventMessage(WorldEventMessage)` | `Assets/Scripts/WorldEngine/World.cs:2272` |
| 11 | `World.GenerateTerrain(GenerationType, Texture2D)` | `Assets/Scripts/WorldEngine/World.cs:2551` |
| 12 | `World.GenerateRandomHumanGroups(int, int)` | `Assets/Scripts/WorldEngine/World.cs:2673` |
| 13 | `World.GenerateTerrainAltitude()` | `Assets/Scripts/WorldEngine/World.cs:3243` |
| 14 | `World.GetMountainRangeFromRandomNoise(...)` | `Assets/Scripts/WorldEngine/World.cs:3481` |
| 15 | `World.CalculateAltitude(float)` | `Assets/Scripts/WorldEngine/World.cs:3515` |
| 16 | `World.GenerateTerrainRainfall(TerrainCell, ...)` | `Assets/Scripts/WorldEngine/World.cs:3642` |
| 17 | `World.DrainToNeighbors(TerrainCell, ...)` | `Assets/Scripts/WorldEngine/World.cs:3927` |
| 18 | `World.GenerateDrainageBasins(bool)` | `Assets/Scripts/WorldEngine/World.cs:4130` |
| 19 | `World.GenerateTerrainTemperature(TerrainCell)` | `Assets/Scripts/WorldEngine/World.cs:4347` |
| 20 | `World.GenerateTerrainBiomes(TerrainCell)` | `Assets/Scripts/WorldEngine/World.cs:4529` |
| 21 | `World.CalculateBiomePresence(TerrainCell, Biome)` | `Assets/Scripts/WorldEngine/World.cs:4950` |
| 22 | `Manager.WorldWidth` / `WorldHeight` | `Assets/Scripts/WorldEngine/Manager.cs:160-161` |
| 23 | `Manager.ExecuteTasks(int)` | `Assets/Scripts/WorldEngine/Manager.cs:889` |
| 24 | `Manager.AddUpdatedCell(TerrainCell, CellUpdateType, CellUpdateSubType)` | `Assets/Scripts/WorldEngine/Manager.cs:1175` |
| 25 | `Manager.GenerateNewWorld(int, Texture2D)` | `Assets/Scripts/WorldEngine/Manager.cs:1366` |
| 26 | `Manager.SaveWorld(string)` | `Assets/Scripts/WorldEngine/Manager.cs:1537` |
| 27 | `Manager.LoadWorld(string)` | `Assets/Scripts/WorldEngine/Manager.cs:1599` |
| 28 | `Manager.UpdateTextures()` | `Assets/Scripts/WorldEngine/Manager.cs:2624` |
| 29 | `Manager.LoadMods(ICollection<string>)` | `Assets/Scripts/WorldEngine/Manager.cs:5169` |
| 30 | `CellGroup.QuarterGenSpan` / `GenerationSpan` / `MaxUpdateSpan` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:13-16` |
| 31 | `CellGroup.ExactPopulation` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:52` |
| 32 | `CellGroup.PostUpdate_BeforePolityUpdates_Step1()` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:1030` |
| 33 | `CellGroup.SetupForNextUpdate()` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:1112` |
| 34 | `CellGroup.ConsiderLandMigration()` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:1345` |
| 35 | `CellGroup.ConsiderSeaMigration()` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:1442` |
| 36 | `CellGroup.Update()` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:1706` |
| 37 | `CellGroup.EvaluateAcculturation(...)` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:1919` |
| 38 | `CellGroup.CalculateNextUpdateDate()` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265` |
| 39 | `CellGroup.PopulationAfterTime(long)` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2393` |
| 40 | `CellGroup.PostUpdatePolityProminences(bool)` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2675` |
| 41 | `CellGroup.AddPolityProminenceValueDelta(...)` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2856` |
| 42 | `CellGroup.NormalizeProminenceValues(float)` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:3052` |
| 43 | `CellGroup.CalculateNewPolityProminenceValues(bool)` | `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:3094` |
| 44 | `TerrainCell.EstimatePopulationCapacity(Culture)` | `Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:390` |
| 45 | `TerrainCell.CalculateRelativeMigrationValue(...)` | `Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:632` |
| 46 | `TerrainCell.GenerateInitId(long)` | `Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:785` |
| 47 | `TerrainCell.GetLocalRandomInt(long, int, int)` | `Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960` |
| 48 | `Polity.GroupUpdateEffects(...)` | `Assets/Scripts/WorldEngine/Polities/Polity.cs:1347` |
| 49 | `Polity.RunCensus()` | `Assets/Scripts/WorldEngine/Polities/Polity.cs:921` |
| 50 | `Polity.Split(string, Faction)` | `Assets/Scripts/WorldEngine/Polities/Polity.cs:437` |
| 51 | `Tribe.Tribe(CellGroup)` | `Assets/Scripts/WorldEngine/Polities/Tribe.cs:35` |
| 52 | `Tribe.FindGroupsToTransfer(...)` | `Assets/Scripts/WorldEngine/Polities/Tribe.cs:83` |
| 53 | `Faction.RequestCurrentLeader(...)` | `Assets/Scripts/WorldEngine/Factions/Faction.cs:415` |
| 54 | `Faction.Split(...)` | `Assets/Scripts/WorldEngine/Factions/Faction.cs:487` |
| 55 | `PolityProminenceCluster.RunCensus()`（含行政成本覆盖） | `Assets/Scripts/WorldEngine/Polities/PolityProminenceCluster.cs:72-91` |
| 56 | `CellCulture.MergeCulture(Culture, float)` | `Assets/Scripts/WorldEngine/Cultures/CellCulture.cs:318` |
| 57 | `CellCulture.PostUpdateProminenceCulturalProperties(...)` | `Assets/Scripts/WorldEngine/Cultures/CellCulture.cs:493` |
| 58 | `PolityCulture.GenerateNewLanguage()` | `Assets/Scripts/WorldEngine/Cultures/PolityCulture.cs:42` |
| 59 | `CellCulturalPreference.Update(long)` | `Assets/Scripts/WorldEngine/Cultures/Preferences/CellCulturalPreference.cs:78` |
| 60 | `CellCulturalKnowledge.UpdateValueInternal(...)` | `Assets/Scripts/WorldEngine/Cultures/Knowledges/CellCulturalKnowledge.cs:149` |
| 61 | `Discovery033.CalculateTriggerDate(CellGroup)` | `Assets/Scripts/WorldEngine/Cultures/Discoveries/Discovery033.cs:214` |
| 62 | `EventGenerator.TryGenerateEventAndAssign(...)` | `Assets/Scripts/WorldEngine/Events/Event Generation/EventGenerator.cs:386` |
| 63 | `ModDecision.AutoEvaluate()` | `Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191` |
| 64 | `DecisionLoader.Load(string)` | `Assets/Scripts/WorldEngine/Decisions/Decision Generation/DecisionLoader.cs:64` |
| 65 | `Context._entities` | `Assets/Scripts/WorldEngine/Modding/Contexts/Context.cs:69` |
| 66 | `MigrationPopulation.SplitFromSourceGroup()` | `Assets/Scripts/WorldEngine/Groups/MigratingPopulation.cs:142` |
| 67 | `MigratingPolityPopulation.MergeIntoGroup(CellGroup)` | `Assets/Scripts/WorldEngine/Groups/MigratingPolityPopulation.cs:110` |
| 68 | `TribeFormationEvent.CalculateTriggerDate(CellGroup)` | `Assets/Scripts/WorldEngine/Events/TribeFormationEvent.cs:26` |
| 69 | `BiomeCellRegionBuilder.TryGenerateRegion(...)` | `Assets/Scripts/WorldEngine/Regions/BiomeCellRegionBuilder.cs:199` |
| 70 | `GuiManagerScript.Update()` | `Assets/Scripts/2D/GuiManagerScript.cs:555` |
| 71 | `GuiManagerScript.TryResolvePendingDecisions()` | `Assets/Scripts/2D/GuiManagerScript.cs:2654` |
| 72 | `MapScript.RefreshTexture()` | `Assets/Scripts/2D/MapScript.cs:107` |
| 73 | `BinaryTree.FindLeftmost(...)` | `Assets/Tools/Scripts/BinaryTree.cs:228` |
| 74 | `PerlinNoise.MaxPermutationValue` | `Assets/Tools/Scripts/PerlinNoise.cs:6` |
| 75 | `RngOffsets` 常量区间 | `Assets/Scripts/WorldEngine/RngOffsets.cs:1-48` |
| 76 | `Identifiable.ToString()`（ID 格式） | `Assets/Scripts/WorldEngine/Identifiable.cs:68-71` |
| 77 | `DatedValue<T>.Value` | `Assets/Scripts/WorldEngine/DatedValue.cs:20-36` |
| 78 | `Tribe.UpdateInternal()`（空实现） | `Assets/Scripts/WorldEngine/Polities/Tribe.cs:128-130` |

## F. 项目专有术语/枚举速查

| 术语 | 含义 | 出处 |
|---|---|---|
| `Polity` / `Tribe` | 政体；“部落”是当前唯一实现的政体类型（`PolityType { Any, Tribe }`） | `PolityInfo.cs:3-7`、`Tribe.cs:13-14` |
| `Faction` / `Clan` | 派系；“氏族”是唯一实现类型，隶属 Polity，有核心格与领袖 | `Faction.cs:13`、`Clan.cs:32` |
| `CellGroup` | 一格的人口群（聚合代理），持有文化、prominence 集合、FactionCores、迁徙状态 | `CellGroup.cs:7` |
| `Prominence`（`PolityProminence`） | 某政体在某格人口中的影响力份额 [0,1]，Σ≤1，未组织人群 = 1−Σ；领土/语言/文化传播的基础 | `PolityProminence.cs:12-31`、`CellGroup.cs:2835-2838` |
| `UB` / `Unorganized Bands` | 未被任何政体覆盖的人口（`1 − TotalPolityProminenceValue`） | `CellGroup.cs:2835-2838` |
| `CoreGroup` | 政体的核心格（其 DominantFaction 的核心格） | `Polity.cs:58-62`、`:504-530` |
| `CoreRegion` | 政体核心区域（迁移与扩张范围约束） | `Polity.cs:201-238`、`TerrainCell.cs:651-682` |
| `DominantFaction` | 政体内影响力最大/主导的派系 | `Polity.cs:583-663` |
| `CellCulture` / `FactionCulture` / `PolityCulture` / `BufferCulture` | 分别挂在格/派系/政体/迁徙缓冲上的文化对象 | `Cultures/` |
| `Preference` | 偏好：authority/cohesion/isolation/aggression（Mod 定义） | `Mods/Base/Preferences/preferences.json` |
| `Activity` | 活动：farming/foraging/fishing（硬编码） | `CellCulturalActivity.cs:39-54` |
| `Skill` | 技能：每个 biome 的 `*_survival`、`seafaring` | `BiomeSurvivalSkill.cs:11`、`SeafaringSkill.cs:16` |
| `Knowledge` | 知识：shipbuilding/agriculture/social_organization（整数 0..limit） | `CellCulturalKnowledge.cs:83-110` |
| `Discovery` | 发现：布尔解锁，带 gainEffects/lossEffects；由事件触发 | `Discovery.cs`、`Mods/Base/Discoveries/discoveries.json` |
| `KnowledgeLimit` | 知识上限对象，`limit += N` 由发现效果修改 | `KnowledgeLimit.cs` |
| `Region` / `CellRegion` / `SuperRegion` | 区域/Cell 级区域/含 enclave 的超区域 | `Region.cs`、`CellRegion.cs`、`SuperRegion.cs` |
| `RegionAttribute` / `Element` | 区域属性（如 desert/forest/delta）与命名要素（stone/tree/wood…） | `Mods/Base/RegionAttributes/region_attributes.json`、`Elements/elements.json` |
| `Territory` | 政体领土格集合，含外边界/内边界/封闭区/区域访问 | `Territory.cs` |
| `Route` | 海上迁徙路径（沿海加权随机游走，可 Consolidated 存盘） | `Route.cs` |
| `GenerationType`（enum, Flags） | 地形重生成位标志：Temperature/Rainfall/TerrainNormal/TerrainRegeneration/…/LayerRegeneration/DrainageGeneration | `World.cs:11-21` |
| `CellUpdateType`（Flags） | None/Cell/Group/Region/Territory/Route/Cluster/Language/All | `TerrainCell.cs:19-32` |
| `CellUpdateSubType`（Flags） | None/Culture/Population/Terrain/Relationship/Membership/Core/CoreDistance/All | `TerrainCell.cs:35-49` |
| `Direction` | Null=-1, North=0, NE=1, East=2, SE=3, South=4, SW=5, West=6, NW=7 | `TerrainCell.cs:6-17` |
| `MigrationType` | Land=0, Sea=1 | `MigratePopulationEvent.cs:8-12` |
| `PlanetOverlay` | 40+ 叠加层枚举（Population/PolityTerritory/PolityProminence/DrainageBasins/Language/MigrationPressure/UpdateSpan 等） | `Manager.cs:34-77` |
| `PlanetView` | Elevation/Biomes/Coastlines | `Manager.cs:27-32` |
| `DevMode` | None/Basic/Advanced（调试统计开关） | `Manager.cs:99-104` |
| `AutoSaveMode` | Deactivate/OnRealWorldTime/OnGameTime/OnRealWorldOrGameTime/OnRealWorldAndGameTime | `Manager.cs:117-124` |
| `GuideType` | Player/Simulation/All（决策选项归属） | `Context.cs:7-12` |
| `ModDecision` / `ModAction` / `EventGenerator` | 决策/玩家行动/事件生成器（Modding 三大内容类型） | `Decisions/`、`Actions/`、`Events/Event Generation/` |
| `Modding033` | 0.3.3 旧条件/效果/因子体系（遗留 Mod 兼容） | `Assets/Scripts/WorldEngine/Modding033/` |
| `SaveLoadTest` | 生成→模拟→存→读→继续模拟的确定性回归测试 | `Assets/Scripts/Tests/SaveLoadTest.cs` |
| `DatedValue<T>` | 按世界日期懒重算的值容器 | `DatedValue.cs` |
| `PerlinNoise.GetPermutationValue` | 局部 RNG 的底层哈希排列表 | `Assets/Tools/Scripts/PerlinNoise.cs` |

## G. 未验证项与待核验清单

1. **运行时行为**：未运行 Unity 工程，未能实测“Unlimited 速度下 `World.MaxSupportedDate=long.MaxValue` 可推进多远”、1000 年/秒时的帧率与内存占用。
2. **疑似 bug 的影响量级**：
   - `PolityProminenceCluster.RunCensus` 行政成本覆盖（`PolityProminenceCluster.cs:80-81`）对 `dominant_faction.administrative_load` 与决策阈值（如 `> 500`、`> 100000`）的实际影响未跑数值验证。
   - `CalculateProminenceDeltaOffset` 统一偏移法（`CellGroup.cs:2936-2956`）在连续迁徙/同化后产生的漂移幅度未验证。
   - `CellCulture.MergeCulture/UnmergeCulture` 非守恒（`CellCulturalPreference.cs:50-52` 等 TODO）对长期文化地图的影响未验证。
3. **字典遍历顺序对确定性的影响**：`PolityProminence.NeighborProminences`（`HashSet`）与 `Group.Neighbors`（`Dictionary`）遍历顺序是否会影响 `CalculateProminenceDistancesToCores` 的并列决断、从而影响 `ClosestFaction`/`Territory`，需用 `SaveLoadTest` 或对比运行验证。
4. **`World.GenerateRandomHumanGroups` 是否会把初始组放到水格**：`Mods/Base/Biomes/biomes.json` 中 water biome `survivability=0`，但若 Mod 改值，可能入选；未验证。
5. **`Discovery.Discoveries` 与 `Discovery033.Discoveries` 的同名优先级**：`World.GetDiscovery` 先查新后查旧（`World.cs:2516-2529`），`Discovery.cs:23-31` 警告行为与加载顺序相关，未做实测。
6. **`WorldEventMessage` 待显示队列在存读档后的丢失**：由 `World.Synchronize` 未处理 `_eventMessagesToShow` 推断，未运行复现。
7. **`Assets/Shaders/NewComputeShader.compute`**：未发现 C# 引用；可能是实验残留或运行时动态加载（未找到 `Shader.Find`/`Resources.Load` 调用），用途未验证。
8. **`Assets/Scripts/3D/PlanetScript.cs`、`OctahedronSphereCreator.cs`**：未通读，球面网格/相机/纹理刷新细节未验证。
9. **`Modding/Entities`、`Modding/Expressions`、`Modding/Requests` 的具体实现**：只读了 `Context.cs`、`ExpressionBuilder.cs` 入口与 Modding Guide，未逐类核对所有实体属性（如 `target.polity.core_region_saturation` 的 getter 所在文件与行号）。
10. **Modding Guide 其余 20 篇指南**（action/biome/decision/discovery/effects/entities/event/function/string 等）未读，可能存在未在代码中发现的扩展点或限制。
11. **`random worlds notes` 中“sovereignty evolution（crown/throne/bloodline；land/people）”与“rivers explore two cells ahead”**：前者未在代码/Mod 中发现对应实现 `[推断]`；后者可能对应 `GetChannelledAltitude(maxDepth=5)`，未确认。
12. **`Modding033` 与 `Modding` 双栈**：旧条件/效果/因子类未读，0.3.3 Mod 在 0.3.4 下的实际兼容表现未验证。
13. **`Manager.cs` 的 `AttributeOverrides`（`Manager.cs:5101-5106`）**：当前返回空覆盖，是否历史遗留/曾用于处理多态/重命名未确认。
14. **`Tribe.TransferGroups` / `Polity.TransferGroups` / `Polity.MergePolity`**（`Polity.cs:664-685`、`:1711-1758`）未逐行读，部落合并逻辑细节待核。
15. **`Faction.CalculateAdministrativeLoad` 在 `Clan` 的完整实现**（`Clan.cs:195-232` 附近）只读了开头（依赖 `social_organization`，≤0 返回 `Infinity`），公式细节未验证。

## H. 关键机制中文详解（补足中文叙述，便于快速讲给团队）

### H.1 为什么这是“世界史模拟器”而不是“即时战略”

从入口看，它没有每帧对所有格做更新：`GuiManagerScript.Update` 每帧只做三件事——执行回投任务、在实时预算内推进事件循环、刷新贴图。真正改变世界的是“未来某天要发生的事件”。例如一次部落形成，先在组满足条件时算出 `TribeFormationEvent` 的触发日期并插入事件树；此后数千年里该组可能只更新了几次（每次更新跨度由 `CalculateNextUpdateDate` 按迁徙压力、技能/知识适应度、人口偏差与 prominence 自适应决定），直到事件到期才创建 `Tribe`、分配初始 prominence、生成语言/名字并记录消息。这种“预测—排程—到点校验—执行”的模式，使得 1000 年/秒的倍速不是靠减少每帧工作量硬撑，而是“同一帧处理同样多的事件、但跨越更大的日期”。代价是所有规则都要能被写成“条件 + 延迟 + 效果”，无法直接表达逐 tick 的连续过程；因此作者把人口写成解析增长、把文化写成按时间跨度缩放的比例更新，把部落内部行为几乎全部交给 Mod 事件脚本（`Tribe.UpdateInternal` 是空实现）。

### H.2 人口、承载量与文化如何互相咬合

每格人口群的“最优人口”不是常数，而是由 `TerrainCell.EstimatePopulationCapacity(Culture)` 算出：先按生物群系混合占比汇总生存度、采集能力与可达性，再乘以三种活动的贡献权重（采集 = 10、农耕 = 5、捕鱼 = 1 的系数乘以面积与相应能力）。采集能力来自每个生物群系的采集系数与对应“生存技能”的熟练度；农耕能力取决于该格可耕比例与农业知识值；捕鱼能力取决于邻域水域占比与造船知识。于是“技术/活动”的变化会直接移动承载量：获得 `plant_cultivation` 发现后，农业知识上限增加并开始积累，农耕活动贡献上升，承载量上升；人口向新的最优值做几何增长；人口密度又通过 `SocialOrganizationKnowledge` 的公式反过来提高社会知识；社会知识达到 6 且人口达到 500，就满足部落形成事件的条件。这是本项目最完整的一条“地理—技术—人口—政治”正反馈链，且每一步都有源码依据。

### H.3 政体、氏族与“影响力份额”的关系

一个政体（目前只有部落）由一个或多个氏族组成，每个氏族有一个核心格，政体有一个核心格与一组核心区域。氏族通过人口群中的 prominence（影响力份额）来“拥有”格子：所有政体在某格上的份额之和不超过 1，剩余部分属于未组织人群。氏族影响力 `Influence` 决定政体文化中各氏族文化的加权比例，也决定谁是主导氏族；当某个氏族在远离其核心格的地区具有足够高的 prominence、且行政负载超过阈值、内聚力偏低时，它可能通过 Mod 决策“分裂”为新氏族；如果它进一步脱离原部落、把与自己最近且连通的组带走，就形成新部落。政体不直接靠数值溢出扩张领土，而是先由玩家行动或 AI 事件把相邻区域加入核心区域，再靠核心区域内的人口迁徙实际定居、提高 prominence，最终被纳入领土。这条链把“宣称”和“定居”分开，使扩张成为可解释、可交互的历史过程。

### H.4 文化、语言与历史记录的真实边界

文化内容分五类：偏好（权威、凝聚、孤立、侵略）、活动（采集、农耕、捕鱼）、技能（各生物群系生存技能与航海）、知识（造船、农业、社会组织，取整数并有上限）与发现（发现即解锁：提高知识上限、开启活动/技能/属性）。每类属性都采用“草稿值—提交值”双缓冲，在事件到点时按时间跨度做一次比例更新，所以文化在短期（年）几乎不变、在千年尺度才会明显漂移。语言由程序化语音与语法生成：每个政体在核心格文化没有语言时生成一套完整语言（音节集、冠词、示性、词素），随后随政体影响力传播到格子——但没有任何语言分裂、方言或音变规则，这是“名不副实”的最大处。历史记录同样薄弱：只有事件触发时生成的一句话消息，以悬浮面板形式显示十秒后淡出；存档只保存消息 id 用于去重，不保存正文与日期。因此若自研项目想要“历史书/年表/人物传记”，需要从零设计持久编年史，本项目只能提供“消息从哪来”的入口参考。

### H.5 数据驱动与 Mod 的双版本现实

项目对外最鲜明的卖点是“0.3.4 把所有硬编码决策都改成了 Mod 脚本”，代码也确实把氏族分裂、迁徙、扩张、外交、发现等写成了 JSON 加表达式：条件、权重、效果、延迟、描述文字都在 JSON 里，表达式里可以引用实体属性、调用函数、请求玩家在地图上选目标，`allowedGuide` 决定某选项是给 AI 还是给玩家。但真正数据驱动的边界要看清：决策和事件的目标只支持「派系」；活动只有三种、知识只有三种是写死在 C# 的 `switch` 里，想新增一种知识或活动必须改代码；同时为了兼容 0.3.3 旧 Mod，仓库里保留了一整套旧加载器、旧条件/效果/因子类与旧版发现类，形成“双栈”。因此更准确的说法是：**规则（决策/事件/发现/行动）已经数据驱动，而类型（知识/活动/技能）与目标（派系）仍半数据驱动**。自研项目应把这条经验反过来用：先做 Schema 化的类型表，再写规则 DSL，避免留下硬编码 `switch` 的尾巴。

### H.6 性能与渲染的工程取舍

模拟全部在 Unity 主线程执行，只把生成、读档、存档、导出 PNG 放到线程池，并通过 `ManagerTask` 队列让需要 Unity 对象的操作回到主线程（等待用 `Thread.Sleep(100)` 自旋）。单个模拟步的阶段顺序高度确定：先更新组、落地迁移、组提交、销毁空组、更新领土、排下一轮更新事件、更新派系与政体、回算受影响组、重算核心距离、清理、挂接新事件，最后跳日期。渲染不跟随模拟逐格重画，而是让模拟层把变化的格连同“更新类型/子类型”登记到脏集合；主线程每帧只重写这些格对应的像素块（每格 4×4 像素）并用 `SetPixels32` 上传，切换叠加层时才全图重算。这套“事件驱动模拟 + 脏格增量渲染 + 局部确定性随机”的组合，是项目能在 400×200 网格上跑到 1000 年/秒的结构性原因，也是最适合被自研项目借鉴的骨架。

### H.7 最值得警惕的五个坑（中文速记）

第一，聚合普查里字段写成了赋值而不是累加（区域簇的行政成本只保留最后一个成员的两倍），会让依赖行政负载的决策阈值失真；第二，影响力结算用“统一负偏移”避免负数，作者自己注释承认不是正解，长期会平行漂移所有份额，正确做法是给每次转移记成对事务；第三，文化合并/拆分直接改写草稿值且不可逆，知识/发现不随人口迁出撤销，多轮迁移后文化会漂移并留下“已无人持有的发现”；第四，历史消息只存在十秒，存档不保存正文，想做编年史必须新增持久结构；第五，地图编辑器的局部流域重算函数存在但未接线，改地形后河流数据可能不一致。把这些坑对照到自研项目的守恒、可逆、持久化、数据化与局部重算五条红线上，可以在第一天就避免重蹈覆辙。
