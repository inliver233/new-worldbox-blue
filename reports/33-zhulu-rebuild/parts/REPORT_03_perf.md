## 8. 性能优化、并发与 GPU

逐鹿运行在 Unity/Mono（net48）上，全部模拟逻辑在主线程；**没有使用 GPU、Compute Shader、SIMD 或 Job System**，性能工作集中在「把跨年尖峰摊平、把高频查询缓存、把后台 IO 移出主线程、把无限增长的 UI 对象变成虚拟列表」。

### 8.1 时间片与预算（主线程尖峰治理）

- **按国年度队列 4ms + 8 国双停止**（`Scripts/Adapters/ZhuluYearDriverPatch.cs:73-102`）：注释给出依据「60fps 下约占 25% 帧预算，无感」；跨年帧只做 O(1) 入队。这是「把年度结算摊到后续帧」而不是跨帧协程的做法：状态仍按 `_pendingYear` 的年份结算，跨年残留继续补完。
- **全局年度 5 阶段 × 3s**（`ZhuluYearDriverPatch.cs:211-275`）：跨年后约 15 秒摊完，消除单帧全局系统尖峰；阶段 0 的 `NewWorldFallback` 与 Benchmark 也被摊入。
- **分片名字同步**：`ZhuluChineseNameService.TickAuthority`（`Scripts/Naming/ZhuluChineseNameService.Sync.cs:67-160`）每 10 次 tick（约 30 秒）做清理/同步；全量人名同步分 1/3 单位、3 轮≈90 秒覆盖全部（`shard = count/3+1`，`phase = (_tickCounter/10)%3`）；王国名同步在跟踪条目 >12 时每 tick 只处理 `idx%3` 相位片，全量周期从 3 秒放宽到约 9 秒（注释行 134-136）。
- **保存前先 `TickAuthority`**：玩家改名后立刻保存的窗口期，`SaveWorld_Prefix` 先捕获外部改名再收集快照（`Scripts/Adapters/ZhuluSavePatch.cs:106-109`）。

### 8.2 缓存与数据结构优化（带作者自述的量化）

| 优化 | 机制 | 锚点 | 作者自述数字 |
|---|---|---|---|
| 数值管道 O(1) 求值 | 写时复制 `AggSnapshot` 按 (通道,国家) 预聚合；`_aggDirty` 双检重建；`Suspended` 时直接返回基准 | `Scripts/Gameplay/ModifierPipeline.cs:48-102, 163-197` | 原 O(计划数) 线性扫描：3000 单位 × 500 计划 × 4 通道 ≈ 600 万次字符串比较（行 39-42） |
| 并发安全修复 | 构建期锁内私有字典 + 整体替换只读快照；读者无锁 | `ModifierPipeline.cs:43-47, 57-59` | 实机回归：`Kingdom.getTaxRateLocal` 非主线程调用导致 Dictionary 并发写异常（Player.log 实测） |
| 年度清理死计划 | `PruneDeadPlans(year)` 每年最多一次移除死国/亡城计划 | `ModifierPipeline.cs:120-149` | 灭国不触发 RemovePlan，计划按世纪累积拖慢遍历（行 122-123） |
| 反射元数据缓存 | `OfficialRatingManager` 缓存 `Actor.data` 的 `FieldInfo` 与 `ActorData.Item` 的 `PropertyInfo`；`GetActorKills/GetActorDamage` 同 | `Scripts/Domain/OfficialRatingManager.cs:41-75, 77-128` | 原每年 4.8 万次反射调用 GC 尖峰，缓存后快 1–2 个数量级（行 42） |
| 王国查找按年缓存 | `KingdomExt` 的 `_kingdomCache` 按 `CurrentYear` 刷新；读档/新世界 `InvalidateKingdomCache`；缓存未命中回退遍历 | `Scripts/Persistence/KingdomDataExt.cs:59-121`；`Scripts/Main.cs:155` | 曾因读档瞬间年份未恢复导致缓存过期不重建，误判「郑朝对应王国已灭亡」（行 63-64） |
| 铭牌爵位年度缓存 | `NameplateTierPatch._tierNameCache` 按年缓存 tier 名；贴图 Sprite 缓存含失败占位 | `Scripts/Adapters/NameplateTierPatch.cs:27-31, 61-103` | 避免每次铭牌刷新三重服务查询（行 27）；防每帧重试 IO（行 99） |
| 分裂门控年度缓存 | `VanillaSplitGate` 按国按年缓存「是否放行分裂」，AI 行为每 tick 调也不做 O(国²) | `Scripts/Adapters/SplitEventsPatch.cs` 同文件 `CityMakeOwnKingdomPatch.cs:78-131` | 注释：`IsMandateHolder` 是全王国实时扫描，不缓存=每帧 O(国²)（行 79-80） |
| 入口检查年度缓存 | `OfficeManager._lastScanYear`、`KejuManager._lastKejuYear`、`PersonHistoryManager._lastScanYear`、`RegimeManager._lastCheckYear`、`FactionPoliticsManager` 去重 | 各文件 | 防年度系统被多次调用重复执行 |
| 国君集合预构建 | `PersonHistoryManager.OnGlobalYear` 先建 `HashSet<Actor> kings` 再扫 unit | `Scripts/Domain/PersonHistoryManager.cs:143-163` | 原每新 unit 遍历全部王国，万级 unit × 60 国（行 145-146） |
| 门第速查表 | `OfficeManager.BuildPedigreeMap` 每国每年一次构建，避免每候选遍历家族成员链 | `Scripts/Domain/OfficeManager.cs:751-753, 812-823` | — |
| 名单/热路径去重 | `Purposes` 字典、`_warnedPolicyFailures` 去重告警、`LogRateLimited` 限频、`_stats` 等 | `PolicyManager.cs:1188-1191, 1201-1206` | 实测单局 53 年 570+ 条同义告警淹没真故障（行 1202-1203） |
| 插桩 2MB 上限 | `ZhuluTrace.Write`、`RegimeManager` power_trace 超 2MB 停写 | `Scripts/Core/ZhuluTrace.cs:13-35`；`RegimeManager.cs:375-395` | 防无限膨胀 |
| 虚拟列表 | `ZhuluVirtualList<T>` 行高固定，只实例化可见区±1 行，滚出即 `Destroy`（非池化） | `Scripts/UI/ZhuluVirtualList.cs:8-96` | 「任意条数下同时存活对象 ≈ 可见行数+2」（行 13） |
| 文字/贴图注入去重 | `ZhuluSpriteInjector.TryInject` 进程内 `HashSet` 去重，避免重复 `addSprite` 抛键冲突 | `Scripts/Assets/ZhuluSpriteInjector.cs:8-50` | 审计：全量注入后又被特质/身份/王族各注入一遍，单局 ~44 次重复键异常（行 11-17） |

### 8.3 并发与外部 IO

- 唯一真正的后台线程来自 LLM 服务：`LlmEmperorService` 注释写明「线程模型：Enqueue 在主线程；后台线程只做 HTTP 与解析；写 Store 只在 Pump（主线程）」（`Scripts/Interop/LlmEmperorService.cs:70-74`）。串行执行（同时只允许 1 个在途请求，避免撞 RPM），用 `_lock` 保护 `_queue/_completed/_inflightOrQueued`，`Interlocked.CompareExchange` 判定 worker 是否在跑，`Main.Update` 每帧 `Pump()`（`Scripts/Main.cs:133`）。
- `ModifierPipeline` 的跨线程读取（见上表）是唯一需要兼容「游戏内部多线程调用」的组件；其余单例的状态假设只在主线程读写。
- 存档 IO：gzip 压缩（默认开）把单档 543–767KB JSON 压到约 1/8（`Scripts/Persistence/ZhuluSnapshotCodec.cs:11-13`）；原子写 `.tmp` + `File.Replace`（失败回退删除+移动）；三代备份（`.bak.1/.bak.2/.bak` 轮转，`Scripts/Persistence/ZhuluSaveCore.cs:89-158`）。

### 8.4 已知性能债与风险点 [归纳]

1. **全量年度遍历单位**：`IdentityClassifier.OnKingdomYear`、`KejuManager.RunLevelKeju`、`PersonHistoryManager.OnGlobalYear`、`OfficialRatingManager` 评分等每年会对全图所有 `Actor` 做多次线性扫描与字符串比较；在万人级大图上可能成为年度尖峰主要来源（`IdentityClassifier.cs:151-157`、`KejuManager.cs:554-578`）——虽有 4ms 按国分帧，但单国若单位极多仍可能超过 8 国上限的时间预算（单国处理不可抢占，`ZhuluYearDriverPatch.cs:84-101` 只在国与国之间检查预算）。
2. **O(国²) / 重复扫描**：`ZhuluWarService.TickTotalWarAI` 对每个未交战王国嵌套遍历所有王国检查 `CanTotalWar`，其中 `CountPastWars` 每次遍历世界史册（`ZhuluWarService.cs:323-372, 299-320`）；`GetMandateHolderId()` 每次实时扫描全王国（作者有意为之，`OrthodoxMandateManager.cs:42-43`），而多个 `IsMandateHolderForKingdom` 调用点分散在各系统。
3. **零分配承诺不完整**：`ZhuluBenchmark.Measure` 不分配，但大量 `foreach` + LINQ（`FactionPoliticsManager`、`KejuManager`）与每帧 `CaptureWorldSnapshot` 类方法会分配[推断]。
4. **`ModifierPipeline.Priority` 未被使用**：注释写了 Priority 默认 100，但聚合只按加/乘求和，没有消费优先级；若未来需要「高优先级覆盖低优先级」需重新设计 [归纳]。
5. **无 GPU/并行模拟**：所有模拟逻辑仍是单线程，瓶颈在宿主主线程；作者选择「少做、分摊、缓存」而非并行化，这对 Mod 场景是合理的（无法改宿主引擎）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 快照 v5 存档流程

- **保存**（`Scripts/Adapters/ZhuluSavePatch.cs:102-121` → `Scripts/Persistence/ZhuluSaveCore.cs:55-86`）：`SaveManager.saveWorldToDirectory` 的 Prefix 先 `TickAuthority()` 捕获改名，再 `ZhuluSaveCore.Save(pFolder)`：
  1. `EnsureSchemaRegistered()` 幂等注册 25 个分区（见 §14 关于自检期望 23 的漂移）；
  2. `CollectAllV5()` 遍历注册表调用 `CaptureStates()`；任一分区异常：`StrictSave`（默认 true）→ 抛 `ZhuluSaveBlockedException` 从 Harmony Prefix 上抛，**阻止本次游戏存档**（注释：「快照与游戏档不一致的残缺档比存不了更糟」，行 50-54、306-324）；关闭则记日志继续；
  3. `ZhuluSnapshotV5.Serialize()`（Newtonsoft，`Formatting.Indented`，`Scripts/Persistence/ZhuluSnapshotV5.cs:26-29`）；
  4. 原子写 `.runtime/zhulu_snapshot.json`，再轮转存档目录的三代备份后原子写 `<saveFolder>/zhulu_snapshot.json`（`ZhuluSaveCore.cs:64-73, 89-158`）；
  5. 编码：`SnapshotGzip` 默认开 → `GZipStream(CompressionLevel.Optimal)`；读取端按魔数 `1F 8B` 自动识别 gzip/纯文本，不依赖扩展名或配置（`Scripts/Persistence/ZhuluSnapshotCodec.cs:25-60, 14-20`）。
- **读档**（`loadWorld` Postfix → `LoadWorld_Postfix`，`ZhuluSavePatch.cs:126-143` → `ZhuluSaveCore.cs:164-242`）：
  1. `TryReadRawSnapshot` 回退链：主文件 → `.bak.1` → `.bak.2` → 旧版 `.bak`，逐个尝试解码（行 326-351）；
  2. 版本检查：`Version < 5` → 记 Error、`ResetAllSystems()`、按新世界初始化（本版本不再支持旧格式读取，`ZhuluSnapshotV5.cs:8-9`；`ZhuluSaveCore.cs:174-184`）；
  3. 无有效快照 → 干净初始化（行 188-198）；
  4. `world_id` 校验防串档（宿主 `MapStats.custom_data` vs 快照），不一致 → 拒绝恢复（行 200-209）；
  5. 快照 `WorldId` 为空 → 判新世界初始化漏跑 → `NewWorld()` + 补建 4 党空壳（行 211-221）；
  6. `ZhuluSaveSchema.RestoreAll(snap)`：跳过缺失分区；用 `JToken.FromObject(raw)` + `MakeGenericType(Dictionary<string,TState>)` + `token.ToObject(...)` 显式转回强类型（不依赖 `$type` 内嵌类型名）；单分区失败仅 Error 并跳过（`Scripts/Persistence/ZhuluSaveSchema.cs:112-132`）；
  7. 写回运行时工作副本、`LlmEmperorService.ResetForNewWorld()`、`ZhuluYearDriverPatch.ResetYear()`、`ZhuluChineseNameService.ResetPersonNameSeed()`、`TraitManager.ResetFallenBaseline()`、标记 `_pendingNameSync=true` 等世界就绪后同步国名（`ZhuluSaveCore.cs:223-236`；`ZhuluSavePatch.cs:131-137`）。
- **新世界**：`NewWorld()` 生成新 GUID、写宿主 `zlr_world_id`、`ResetAllSystems()`（24 个系统逐一重置，`ZhuluSaveCore.cs:373-403`）、`FactionManager.ResetForNewWorld/ResetNewWorld` 标志、删除 `.runtime` 残留快照（行 245-263）。
- **重置时序 bug 的痕迹**：注释记录「ResetRuntime 不重置 `_lastMandateCalcYear` 导致读更早年份档后天命永不结算」（`OrthodoxMandateManager.cs:1982-1985`）；`FactionPolitics` 的 `_freshWorld` 硬门曾把旧档党争整链静默，后改为「有党派即运行」（`FactionPoliticsManager.cs:359-360`）。
- **读档时序**：`loadWorld` 触发时 `World.world` 仍是旧世界；`finishMakingWorld` 启动时也触发；因此「读档后国名同步」用 `_pendingNameSync` 推迟（`ZhuluSavePatch.cs:20-29, 146-158, 185-217`）。

### 9.2 数据驱动与 Mod 配置

- **玩家开关 `Configs/FeatureFlags.json`**：30 行、29 个键（`FeatureFlags.json`），由 `ZhuluConfig.Load()` 逐行解析（不依赖 JSON 库：找 `:` 切 key/value，`bool.TryParse`、`int.TryParse` 加范围 `Mathf.Clamp`），未知键忽略、缺失保默认（`Scripts/Core/ZhuluConfig.cs:100-146`）；`Save()` 整体重写并保留全部字段（行 149-193）。代码默认与 JSON 存在差异：`abdication_enabled` 代码默认 `true`（`ZhuluConfig.cs:40`）而 `FeatureFlags.json` 为 `false`；`mandate_tick_interval` 代码默认 10 而 JSON 为 5；`keju_interval_years` 代码默认 5（JSON 5）。
- **NML ModConfig**：`default_config.json` 定义 `SplitEventsEnabled` SWITCH（默认 `false`），回调 `ZhuluRebuild.Core.ZhuluModConfig:SetSplitEventsEnabled`；`ZhuluModConfig.Initialize(GetConfig())` 在 `OnModLoad` 同步（`Scripts/Main.cs:53-58`；`Scripts/Core/ZhuluModConfig.cs:20-48`）。但代码字段注释写「阶段2L：默认开启（用户要求全开）」且初始值 `= true`（`ZhuluModConfig.cs:17`），而类注释写「默认 false（禁用）」——**同一文件内默认值口径自相矛盾**，实际以 `default_config.json` 的 `false` 覆盖为准 [归纳]。
- **JSON 数据文件**：
  - `Configs/Policies.json`（31 条）—— `PolicyManager` 用 `JsonUtility.FromJson<PolicyJsonWrapper>("{\"items\":" + json + "}")` 解析，按 id 覆盖内置定义（见 §5.3）。字段：id/category/categoryTitle/officeId/officeTitle/title/summary/buff/tradeoff/channel/baseValue/tradeoffChannel/tradeoffValue/upkeepPct/requiresMandate/mandateThreshold/minTier（`PolicyManager.cs:175-205`）。
  - `Configs/Traits.json`（10 个特质：id/name/description/positive/stats/condition）——注意 `TraitManager.RegisterAll` 代码里硬编码注册并写 `TraitStats`（`TraitManager.cs:315-330`），JSON 里的 `condition` 字段（如 `king_stability_high`）在 `TraitManager` 中未见读取 [归纳]——属于「数据副本/设计表」，真正生效的是代码。
  - `Configs/Offices.json`（`tiers`：zi/bo/hou/gong… 的 name/minCities/maxCities/kingTitle/systemName/seats/titles/titlesShort）——`OfficeManager` 内有同名硬编码逻辑（`GetExpectedSeats`、`GetOfficeTitle`、`GetLocalSeats`，`OfficeManager.cs:73-186`），未检索到 `Offices.json` 读取点→**疑似未接线或仅文档用** [归纳]（见 §14）。
  - `Configs/EraNames.json`（623 行）：`年号池` + `年号1/2/3` + 年号场1/2 + `美谥/恶谥/美庙号/恶庙号`。`EraNameService.EnsureLoaded` 用简单引号行解析，并**排除分类名与单字**（少于 2 字的谥字不入年号池，行 37-51）。
  - `Configs/ChineseNames.json`（1,917 行）：`surnames`（433 行）、`compoundSurnames`、`maleGiven/femaleGiven/neutralGiven`、`maleNameFirst/Second`、`cityPrefixes/Stems/Suffixes`、`ancientCityNames`、`realmNames`、`clanSuffixes/clanJunwang`、`allianceSuffixes`、`cultureRoots/Suffixes/Names` 等；由 `ZhuluChineseNameConfig` 的 `JsonUtility.FromJson` 加载（`Scripts/Naming/ZhuluChineseNameService.cs:165-182`）。
  - `Configs/NamingExempt.json`：外部 mod 命名豁免前缀列表（`enabled` + `exempt_traits`，含 `*` 前缀匹配支持）；加载用 Newtonsoft JObject；注意 `IsEligibleActor` 中调用该豁免的分支已被注释掉（`ZhuluChineseNameService.cs:189-193`），`IsExternallyGoverned` 保留备用；且旧实现因在 `Actor.getName` 热路径做 23 前缀 × ~62 次编号枚举的 `hasTrait`（≈1400 次/调用）导致卡顿，现改为遍历单位自身少量特质逐条 `StartsWith`（行 206-233）。
  - `Configs/UiLayout.json`：版式比例参数（窗口安全宽高 0.8、总览左右 0.55/0.45、官制卡 3 列 2 行等）——未检索到消费点，疑似 UI 常量表 [归纳]。
  - `Locales/zh.json`：窗口标题/说明，与 `ZhuluBootstrap.RegisterLocaleTooltips` 中的 `LM.AddToCurrentLocale` 硬编码并存（`Scripts/Core/ZhuluBootstrap.cs:52-192`）。
- **Mod 加载方式**：`mod.json` 声明 `Dependencies: []`、`OptionalDependencies: []`、`IncompatibleWith: []`、`targetGameBuild: 549`，源码模式由 NML 本地编译；`Tests/` 被 `ZhuluRebuild.csproj:80` 排除，不会被 NML 编译进 Mod（`Tests/ZhuluRebuild.Tests.csproj` 注释）。
- **配置/密钥脱敏**：`.runtime/llm.json` 存 AI 配置；`LlmConfigStore.MaskKey` 只显示前 4 位（`Scripts/Interop/LlmConfigStore.cs:170-171`）；README 称「API Key 只保存在你自己电脑的 `.runtime/llm.json`，Mod 不上传任何数据」——代码中确认只向用户配置的 `Endpoint` 发请求（`HTTP` 客户端），无其他出站逻辑 [归纳]。

### 9.3 数据迁移与版本策略

- v4→v5 采用**硬切**：`Version < 5` 不再支持读取，按新世界初始化（`ZhuluSaveCore.cs:174-184`）。作者在 `ZhuluSnapshotV5.cs:8-9` 明言「本版本不承担旧档迁移——设计稿 §2.5」。
- 分区内部字段向前兼容：新字段在旧数据缺失时给默认值（如 `OfficeAppointmentRecord.OfficeType` 空→central；`EmperorRecord` 的 `ef.Length > N` 逐段解析，`OrthodoxMandateManager.cs:2114-2145`；`PersonHistoryManager.MigrateCategory` 按关键词把旧六类迁到逐鹿六类，行 274-297）。
- 旧版竖线协议仍作为 Orthodox/Nomadic/Chronicle 三个分区的内部载荷：`OrthodoxState{History: string, Data: Dictionary<string,string>}`（`OrthodoxMandateManager.cs:1896-1920`），注释写明「B5 Orthodox 拆分时将随卷轴协议一并退役」。
- `ResetAllSystems` 清单与注册清单并非完全同步（例如新增的 LLM Store 有 `Clear()`，在 `ResetAllSystems` 行 400-401 有；但 `ClanMemberCapEnforcer`、`KinshipTracker`、`OfficialRatingManager` 无状态无需重置）[归纳]。

## 10. 表现层与交互/网络

### 10.1 窗口注册与入口

- `Main.OnModLoad` 调 `ZhuluBootstrap.RegisterWindows()`（`Scripts/Core/ZhuluBootstrap.cs:195-216`）：用 NML `WindowCreator.CreateEmptyWindow(windowId, windowId)` 创建 13 个空窗，再 `AddComponent<XxxWindow>()` + `Initialize()`；每个窗口独立 `try/catch`「已隔离」（行 233-249）。13 个窗口 ID 常量在 `Scripts/Main.cs:23-36`：`zl_world_overview_window`、`zl_world_wars_window`、`zl_world_chronicle_window`、`zl_settings_window`、`zl_mandate_window`、`zl_person_history_window`、`zl_keju_window`、`zl_faction_window`、`zl_family_window`、`zl_lineage_window`、`zl_llm_window`、`zl_clan_events_window`、`zl_manual_window`、`zl_civilization_window`（实为 14 个 ID，注释称 13 个；`person_history` 与 `clan_events` 等由补丁/侧栏另行打开 [归纳]）。
- 神力栏入口：`TabManager.CreateTab("ZhuluRebuild", "逐鹿", "架空古代政治朝政模拟", tabIcon)`，随后 `tab.SetLayout(new List<string>{ "overview","war","history","mandate","civilization","manual","settings","llm" })`（`ZhuluBootstrap.cs:310-313`）。**注释警告：`SetLayout` 是显式白名单，`AddPowerButton` 加的按钮若不在列表就不显示；新增「llm」时漏加会表现为「代码没错但按钮不出现」**（行 311-312）。按钮点击 → `UiRouter.NavigateTo(...)` + `ScrollWindow.showWindow(id)`（如 `OnLlmClick` 注释：「`Show()` 只负责重建内容，真正把窗口显示出来的是 `showWindow`」，行 401-411）。
- 王国窗口侧栏：`KingdomWindowTabsPatch` 在 `KingdomWindow.showStatsRows` Postfix 里向窗口挂 `zl_right_side`（VerticalLayoutGroup），创建 8 个按钮（国势/官制/国策/邦交/史册/科举或选贤/党争/谱牒），每次刷新 `RebindButtonEvents` 重绑 onClick（`Scripts/Adapters/KingdomWindowTabsPatch.cs:18-150`）。单位窗口的「个人史册」入口由 `UnitWindowPersonHistoryPatch` 注入；氏族窗口的家族入口由 `ClanWindowFamilyPatch` 注入。
- 地图铭牌：`NameplateTierPatch` 只改 `NameplateText.showTextKingdom` 的最终显示文本并复用 `_icon_special` 槽位盖章爵位贴图，不改 `Kingdom.data.name`（`Scripts/Adapters/NameplateTierPatch.cs:11-16, 127+`），且用 `ConditionalWeakTable` 处理池化铭牌的回收。
- 原生 tooltip/图标：`ZhuluRawTooltip.Init()` 注册动态文本；特质/身份图标通过 `SpriteTextureLoader.addSprite` 注入到游戏贴图缓存，使原生角色面板也能显示自绘图标（`TraitManager.cs:225-260`；`IdentityClassifier.cs:95-137`）；另用 Harmony 覆盖 `BaseUnlockableAsset.getSprite` 作为决定性兜底（`TraitManager.cs:266-297`）。

### 10.2 UI 架构与模式

- **骨架基类 `ZhuluScrollWindowBase`**（`Scripts/UI/ZhuluScrollWindowBase.cs:16-150`）：子类只提供 `WindowTitle/WindowWidth/WindowHeight/TitleColor/PlaqueWidth/ContentTopBand/WantsScrollbar/ContentBottomBand` 与 `BuildContent()`；基类统一完成：隐藏原版 tabs 与标题（旧 ScrollView 不能 Destroy——`resetScroll` 会崩，只停用）、背景定尺寸、停用原生 Scroll View、关钮回调位置、返回钮、9-slice 牌匾 + 拖拽双击复位、`RectMask2D` 滚动区（注释：透明 Mask 会裁光内容是历史踩坑）、`VerticalLayoutGroup + ContentSizeFitter` 内容流、可选滚动条。`ZhuluSettingsWindow/ZhuluManualWindow/ZhuluKejuWindow/...` 均继承它。
- **懒构建**：多个窗口注释「`Initialize` 不构建（Canvas 未就绪会偏左）；首次 `OnEnable` 构建，之后只刷内容」（`Scripts/UI/Windows/ZhuluChronicleWindow.cs:14-16`；`ZhuluSettingsWindow.cs:15-17, 41-46`）。
- **虚拟列表**：`ZhuluVirtualList<T>`（见 §8.2）用于长列表（战争/史册等），按滚动位置 `first/last = floor/ceil(scrollY/rowH) ± 1` 增删行。
- **ViewModel 只读投影 + 可解释文案**：`KingdomStateVm.CreateFromAdapterOrMock`（`Scripts/Presentation/ViewModels/KingdomStateVm.cs:46-177`）从 `WorldBoxReadOnlyAdapter` 取事实，聚合爵位/权力/天命/稳定/财政五张 `StateCardVm`（`Title/GradeLabel/NumericDisplay/Trend/MainReason/DetailedFormula`，行 10-18），每张卡带「详细公式」文本（如国库卡 `岁入 = 人口 × 税率 × 户部官效 (x{...}) · 军费 = 常备兵饷 + 战时加成（每场战争，至多3场）`，行 87-88）。游牧国明确走 `NomadicMandateManager` 数据（修复「游牧国恒显 50 分」误用东方天命，行 189-193）。取不到数据时返回 `CreateMockSample` 占位，不抛异常（行 51-54、231-292）。
- **样式与工具**：`ZhuluUIStyle` 提供色板（`Hex.Imperial/Warn/Azure/Muted/Vermilion/Negative…`）、字号、9-slice 辅助、`ReplaceCloseButton`、W13 兜底底色（注释：无 sprite 的 Image 会渲染纯白矩形，是顶部白横条根因，行 179）；`ZhuluWidgets` 提供卡片/按钮/分隔线等；`ZhuluWindowDrag`、`ZhuluTreePanZoom`（谱牒平移缩放）、`ZhuluAvatar`、`ZhuluRawTooltip`。
- **本地化**：窗口标题/描述与全部自定义特质名称通过 `LM.AddToCurrentLocale` 在启动时写入当前语言（`ZhuluBootstrap.cs:52-192`），另有 `Locales/zh.json` 与其重叠；从代码注释看曾出现「缺注册会显示英文 id——爵位教训」（行 119、133）。

### 10.3 交互中的「即点即算」与错误可见性

- 政策/官制窗口操作直接调用 `PolicyManager.Instance.IssuePolicy(..., isPlayer: true)` 等 Domain API；失败原因通过 `WorldTip.showNow(..., "#f73939")` 给玩家可见提示（如体制专属门提示「乃草原体制之政，农耕国家不可颁行」，`PolicyManager.cs:1157-1174`），缺失主持官与国用不足则按 `国:政策` 去重告警并在 UI 上走提示（玩家模式的国用不足「不弹窗，史册已记」，行 1207-1210）。
- 名人/君主窗口使用 `ShiCandidateProvider`、`EmperorTrackSampler`、`LlmCommentStore` 展示谥号/庙号/轨迹/AI 评语状态（`LlmAiStatus{None, Queued, Done, Failed}` 四态，`Scripts/Interop/LlmEmperorService.cs:22-28`、`AiStatusOf` 行 158-170），`LastRejectReason/LastError` 让「点了没反应」变成可见原因（行 172-176）。
- **网络**：无多人同步、无联网玩法；唯一网络是可选 LLM HTTP（见下）。

### 10.4 AI 史官（Interop）——可选的生成式叙事层

- **三协议**：`LlmProtocolKind{ChatCompletions, AnthropicMessages, Responses}`（`Scripts/Interop/LlmProtocol.cs:9-14`）；`ILlmProtocol` 纯函数接口 `BuildPath/BuildHeaders/BuildBody/ExtractText/ExtractError/ExtractFinishReason`（行 32-48）；`ChatCompletionsProtocol` 自动补 `/v1/chat/completions`、空密钥不发 `Authorization`（支持本地 vLLM/Ollama）、不传 `max_tokens` 规避推理模型把额度烧在 reasoning 上（行 66-100 注释）；`LlmResponseValidator` 校验模型输出（只能从候选集选字，`shift` ∈ {−1,0,+1}）。
- **调用策略**：`LlmClient.Call`（`Scripts/Interop/LlmClient.cs:96-...`）对 `LlmFailureKind` 分类：429/超时/5xx 可重试（退避由 `LlmRetryPolicy.MaxAttempts` 控制），401/403 立即熔断且不重试（「无脑重试只会加速封号」，行 59-64；`LlmCircuitBreaker` 行 39-55），400/解析失败不重试；永不向调用方抛异常，全部转为 `LlmCallResult{Success, Text, Failure, Error, Attempts}`。
- **服务队列**：`LlmEmperorService` 幂等键去重、每局请求上限 `MaxRequestsPerGame=100`（`LlmConfig.MaxRequestsPerGame`，`LlmEmperorService.cs:18`）、熔断中直接拒绝且不消耗额度（行 231-237）、`force` 手动重写、`AutoStartWorker=false` 时同步执行便于单测；结果在主线程 `Pump()` 写 `LlmCommentStore`（快照分区 `llm_comments`）并触发 `OnCommentApplied`，由 `OrthodoxMandateManager.HandleAiCommentApplied` 回写谥字/庙号到帝王记录（`ZhuluBootstrap.cs:218-231`；`OrthodoxMandateManager.cs:1043-1058`）。
- **提示词工程原则**：`LlmPromptBuilder` 注释两条原则「只给事实不给结论」「候选集由我们给，模型只能在其中选」（`Scripts/Interop/LlmPromptBuilder.cs:8-13`）；`CommentStyles` 十种笔法（颂体/贬体/白描/问答/咏叹/直陈留白/白话夹古/对照/悲悯/曲笔）+ 门控（颂体仅美谥、贬体仅恶/悯），按皇帝键 `StableHash32` 确定性选取；三体反差示例避免模型仿「褒—然—贬—叹」八股；系统提示明令「只用给定事实，不得新增任何事实性事件或数字」「不得复述谥号庙号本身」（行 95-124）。`PickStyleOf` 见行 73-89。
- **轨迹与断代史**：`EmperorTrackSampler` 采在位轨迹并抽稀到 ≤8 点喂给模型；`ChronicleDigestInterval`（默认 100 年）触发 `TryDigestChronicle`，结果存 `LlmChronicleStore`（快照分区 `llm_chronicles`）；「极盛 N 年」由 `RefreshPeakYear` 计算（`OrthodoxMandateManager.cs:1098`）。注释承认「模型输出非确定，必须落快照，否则读档重请求会让历史评语翻变」（`ZhuluSaveCore.cs:298-302`）——**这是把非确定性 LLM 输出纳入确定性存档体系的正确做法**。
- **隐私与降级**：开关未启用时不入队；无 Key 走本地模板（README 称「不接入也能玩」，代码中 `OrthodoxMandateManager` 的谥法/史评逻辑确实内置本地模板 `PosthumousNameGenerator`/`BuildFallbackDigest`，LLM 是异步增强 [归纳]）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

以下按 Must / Should / Nice 分组；每条给出机制、理由、落地要点、来源锚点与适配代价。

### Must（不做就会在「长线模拟 + 可维护性」上翻车）

1. **统一补丁/扩展登记表 + 运行期屏蔽 + 启动自检**
   - 为什么：外部宿主（或引擎内部热路径）的补丁失败往往静默；逐鹿的 F1 改名补丁因参数个数写错潜伏一年（`ZhuluPatchRegistry.cs:13-23`），补丁登记与 `Harmony.GetPatchInfo` 回查是两次纠偏。
   - 落地要点：`Registry{BuildEntries() → BuildPlan(maskFile) → InstallAll(隔离 try/catch → InstallReport)}`；每个条目有稳定 `Id` 与 `Purpose`；`tests` 断言「每个补丁类都已登记、Id 唯一、手工项数量固定」；启动时对关键方法做 `EXISTS/PATCHED/UNPATCHED` 报告。
   - 锚点：`Scripts/Core/ZhuluPatchRegistry.cs:56-109, 136-180, 236-298`；`Scripts/Core/ZhuluCompatibilityReport.cs:29-129, 211-233`；`Tests/PatchRegistryTests.cs`。
   - 代价：约 400 行治理代码与一份要同步维护的用途表；好处是线上二分定位不改代码。

2. **「跨年事件」统一时钟 + 分帧双停止队列（同 key 合并）**
   - 为什么：年度系统若直接挂在跨年帧会形成尖峰；用 Queue 会因跨年残留重复结算。
   - 落地要点：`Dictionary<id, Entity>` 作待办队列（覆盖即合并）；每帧 `Stopwatch` 预算 + 件数上限双停止；全局系统拆 5 阶段在低频定时器上分批；`YearChanged` 事件广播给 UI；年份回退=世界切换信号。
   - 锚点：`Scripts/Adapters/ZhuluYearDriverPatch.cs:19-29, 73-102, 106-149, 211-275`；`Scripts/Core/ZhuluYearEvents.cs:13-47`；`Scripts/Main.cs:125-184`。
   - 代价：系统必须写成「幂等、可跨帧补完」；需要 `_pendingYear` 语义避免跨年混算。

3. **单一数值修正管道（加算/乘算语义 + 通道常量 + 并发安全读快照）**
   - 为什么：散落各处的 `result *= 1.1f` 会叠乘爆炸、排查困难；热路径高频求值需要 O(1)。
   - 落地要点：`ModifierPlan{SourceId, Target, Channel, Additive, Multiplicative}`；`result=(base+ΣAdd)×ΠMult`；按 (通道,目标) 聚合的写时复制快照（锁内构建 + `volatile dirty` + 引用原子发布）；加算/乘算通道清单；`Suspended` 作软回滚；年度清理已死目标。
   - 锚点：`Scripts/Gameplay/ModifierPipeline.cs:7-17, 48-102, 163-217`；`Scripts/Gameplay/ModifierChannels.cs:8-52`；`Tests/ModifierPipelineEquivalenceTests.cs`（等价性 + 并发守护）。
   - 代价：需要「缓存失效点」纪律（每次写列表都 `InvalidateAgg`），否则读到旧值且难复现——因此必须配等价性测试。

4. **全量快照存档 + 注册表分区 + 世界 ID 防串档 + 原子写与多代备份**
   - 为什么：复杂 Mod 状态分散，宿主 `custom_data` 的读档时序不可靠；单文件损坏/断电需可回退。
   - 落地要点：`ISnapshotSection<TState>{SectionName, CaptureStates(), ApplyStates(dict)}`；`SaveCore` 注册表驱动；`Version` 字段硬切旧版；缺失分区跳过、损坏隔离；`world_id` 双写（快照+宿主 `custom_data`）；`.tmp` + `File.Replace` + 3 代 `.bak`；按魔数识别 gzip；`StrictSave` 失败即抛阻断保存。
   - 锚点：`Scripts/Persistence/ZhuluSaveSchema.cs:25-39, 67-132`；`Scripts/Persistence/ZhuluSaveCore.cs:55-158, 164-242, 271-369, 407-444`；`Scripts/Persistence/ZhuluSnapshotCodec.cs:25-60`；`Scripts/Adapters/ZhuluSavePatch.cs:32-93`。
   - 代价：不可无损兼容旧档（v4→v5 硬切）；每次保存要收集全部分区（作者用 gzip 与 `.runtime` 副本缓解）。

5. **数值/规则可解释、纯函数化、可单测**
   - 为什么：长线模拟的平衡靠迭代，纯函数 + 常量集中 + 解释文本使调参可追踪。
   - 落地要点：把公式抽成 `static` 纯函数并返回 `(score, grade)` 或带 `Reason` 的结构（`NoHeirDecision`、`WarScoreRules`、`OfficialRatingManager`、`EmperorTrackSampler`、`ShiCandidateProvider`）；界面每张卡带 `MainReason/DetailedFormula`；把 `[自述]` 的标定数据与目标分布写进注释；用零依赖控制台测试运行器守护。
   - 锚点：`Scripts/Domain/NoHeirResolver.cs:46-167`；`Scripts/Domain/WarScoreRules.cs:11-71`；`Scripts/Domain/OfficialRatingManager.cs:163-268`；`Scripts/Domain/EmperorTrackSampler.cs:35-166`；`Tests/TestRunner.cs:38-90`；`Tests/DomainTests.cs`。
   - 代价：纯函数需要输入结构（`NoHeirInput/EmperorFacts`）与适配采样，代码量增加；测试工程需要引用宿主 DLL 或抽象掉 Unity 类型（逐鹿用 net10 测试工程吃 net48 主工程，`Tests/ZhuluRebuild.Tests.csproj:19-20`）。

### Should（显著提升质量/可维护性）

6. **确定性哈希骰替代全局随机（关键结算用）**：`DeterministicRandom.Roll01(seedA, year, salt)` 用 FNV-1a 32 位 + 黄金比例终混，返回 24 位定点 `[0,1)`；同输入恒同输出，防 SL、回放一致、零共享状态（`Scripts/Core/DeterministicRandom.cs:13-66`）。自研中把「读档重掷可刷结果」的概率点（考试、战争白和、政变判定）改用确定性骰；风味事件可保留全局随机。代价：种子必须稳定（不能用易变对象哈希）。
7. **可回滚开关（Rollback Flag）**：每个高风险优化都保留旧路径并配开关（`modifier_cache_enabled`、`snapshot_gzip`、`naming_manual_rename_capture`、`no_heir_resolution`、`abdication_enabled`），并写「回滚开关契约」测试（`Tests/FeatureFlagRoundtripTests.cs`）。适合自研也适合 Mod 线上排障；代价是旧代码要保留一段时间。
8. **双体制「数值同构、称谓风味分流」**：东方/游牧用同一套国力点、爵位阈值、官席数量、科举数值、国策效果与党争机制，只替换 `tierId` 表、称号、事件文本与少量数值覆盖；由 `KingdomCivilizationService` 单一权威决定走哪条表（`KingdomCivilizationService.cs:60-96`；`ZhuluTierService.cs:180-190`；`FactionManager.DefaultStanceByType`）。优点：两套文化共享平衡；代价：需要「体制切换」的清晰边界（仅叛乱转正/篡位可重绑）。
9. **年度事件总线 + 分片/虚拟列表的 UI 解耦**：UI 不在 Update 里比年份，而是 `OnEnable` 订阅 `YearChanged`、`OnDisable` 退订；长列表用 `ZhuluVirtualList<T>`（`Scripts/Core/ZhuluYearEvents.cs`；`Scripts/UI/ZhuluVirtualList.cs`）。自研引擎里同样应把 UI 刷新与模拟时间解耦。
10. **把非确定性外部服务（LLM）隔离为后台任务 + 主线程落库 + 快照持久化**：队列/串行/熔断/额度/去重键；结果必须入档，否则读档翻变；提示词限制候选集 + 事实约束 + 确定性文风（`LlmEmperorService.cs:70-260`；`LlmClient.cs:39-160`；`LlmPromptBuilder.cs:22-124`；`LlmCommentStore.cs`）。自研若接生成式文本，照此模式可避免存档不确定与 API 费用失控。
11. **对外稳定门面（Interop Facade）与契约测试**：把下游依赖的私有字段收敛为版本化只读 API（`ZhuluInterop.ApiVersion`），并用测试按下游反射方式守护（`Scripts/Interop/ZhuluInterop.cs:7-31`；`Tests/InteropContractTests.cs`）。自研引擎做 Mod API 时值得照搬。

### Nice（锦上添花）

12. **「运行日志分级 + 限频 + 永不外抛」基础设施**：`LogRateLimited(key, msg, interval)`、`ZhuluGuard.Run/Get`、`ZhuluContext.Emit` 吞掉日志通道自身异常（`Scripts/Core/ZhuluContext.cs:35-79`；`Scripts/Core/ZhuluGuard.cs:16-43`）。
13. **插桩 CSV（`.runtime/*_trace.csv`，2MB 停写）用于平衡数据回收**：`RegimeManager` 的 `power_trace.csv` 记录 `year,kingdom,power,target,newpower,why`（`RegimeManager.cs:373-395`）；`ZhuluTrace` 供 `war_trace/faction_trace`。
14. **资源注入去重器 + 懒加载贴图缓存**：`ZhuluSpriteInjector.TryInject`、`ZhuluAssetLoader.GetSprite` 缓存失败占位（`Scripts/Assets/*.cs`）。
15. **史册「永久/重要/小事件」分层裁剪**：25 年维护桶 + 分桶抽样 + 亡国归档，保证长局史册不爆且主干不丢（`Scripts/Domain/ChronicleManager.cs:159-214`）。
16. **图表化/可解释的政体与财政卡片**：`KingdomStateVm` 的 `DetailedFormula`、`TreasuryReport.Balance` 分解式展示（`KingdomStateVm.cs:77-108`）。

### 不建议照抄（详见 §12）

- 用宿主 `custom_data` 作为复杂状态的权威源并把整段历史序列化成竖线串；
- 一个 2,951 行的「上帝类」管理器（`OrthodoxMandateManager`）与大量字符串 key 拼接的状态（`zlr_*` 键散落）；
- 全库大面积 `catch {}` 静默（作者自己统计约 570 处，`Scripts/Core/ZhuluGuard.cs:7`）；
- 依赖 `AccessTools.Method(Type, "name")` 不校验签名、不校验返回类型的补丁写法（若不配回查机制）；
- 把设计文档/数据表（如 `Traits.json` 的 `condition`、`Offices.json`、`UiLayout.json`）留在仓库却未接线，容易造成「以为改了生效」的错觉 [归纳]。

## 12. 避坑、失败教训与未竟之处

以下每条都来自仓库内的真实注释或代码行为，带锚点；作者在注释里保留了相当完整的「事故档案」，这是本项目除架构外最有价值的资产。

### 12.1 被否/踩坑的架构路线（带证据）

1. **「custom_data 是权威存储、快照只是缓存」→ 被否**：旧 v2 注释「不再依赖王国 custom_data（其读档时序不可靠——曾致天命消失/串档）」（`Scripts/Persistence/ZhuluSnapshot.cs:13-16`）；`ZhuluSaveCore.cs:10-14` 称「快照文件为唯一权威源，读档同步恢复（零等待、零 custom_data 依赖）」。玩家派系状态甚至曾错误落盘到 mods 共享根目录（`PlayerFactionConfig.json`），造成跨存档污染，现改为只读检测+告警不删除（`Scripts/Core/ZhuluBootstrap.cs:22-49`）。
2. **竖线串（`a|b|c`）逐字段拼装作为主存档格式 → 被 v5 分区模型取代**：`ZhuluSnapshotV5.cs:5-9` 与 `ZhuluSaveSchema.cs:10-22` 明确「状态即类型——每系统声明强类型 State POCO（属性名即 JSON 键），竖线位置协议物理消失」；但 Orthodox/Nomadic/Chronicle 三区仍在内部保留旧协议（`OrthodoxState.History` 注释「scroll protocol kept verbatim (B5 will revisit)」），作者承认是阶段性妥协。
3. **`Queue<Kingdom>` 做年度队列 → 改为 `Dictionary` 覆盖合并**：旧 Queue 版「跨年残留被新年重复入队导致双重结算」（`Scripts/Adapters/ZhuluYearDriverPatch.cs:20-22`）。
4. **字符串类型名的 `[HarmonyPatch("Docks", ...)]` → 改用 `typeof` 强引用**：`DegenerateCityGuardPatch.cs:9-16` 记录 v3 教训——字符串类型名在 NML 动态程序集环境下被 Harmony 解析到 `0Harmony` 程序集 → `TypeLoadException` → 五个守卫全部挂载失败成空枪，导致船坞/扩区 NRE 每帧炸断 `CityManager.update` 城市队列，后续城市单位静止饿死（作者自述人口 3000→300）。
5. **`AccessTools.Method(typeof(Actor), "setName", new[]{typeof(string)})` 参数个数写错 → 补丁恒 null、静默未挂载**：实际签名是 `setName(String, Boolean)` / 属性 `name` 的 setter `set_name(String)`；「玩家改名被 ActorNamePostfix 覆盖回权威名（v1.13.1 声称已修的『一改就恢复』实际未修）」潜伏一年（`Scripts/Naming/ZhuluChineseNamePatches.cs:22-34`；`Scripts/Core/ZhuluCompatibilityReport.cs:70-74`）。由此催生「补丁登记表 + 回查」制度。
6. **`[HarmonyPatch(typeof(Kingdom), "setKing")]` 的 Previous King 用 static 字段传递 → 改用 Harmony `__state`**：static `_prevKing` 若 Postfix 中 `ClearReignOnlyTraits` 抛异常导致置空执行不到，下次 `setKing` 会清错人的王权特质（`Scripts/Adapters/KingTraitPatch.cs:20-27`）。
7. **NoHeir 补丁把 `execute` 的返回类型当 `ref bool __result` → IL 编译失败、挂载静默失败**：实际返回 `ai.behaviours.BehResult` 枚举；改为不触碰返回值（永远放行原版）并回查 `Harmony.GetPatchInfo`（`Scripts/Adapters/NoHeirSuccessionPatch.cs:68-79, 91-106`）。
8. **`ActorData`/`stats` 用 `Traverse.Create` 每次反射 → 缓存 `FieldInfo/PropertyInfo`**：注释称年度全量采集 4.8 万次/年反射调用造成 GC 尖峰（`Scripts/Domain/OfficialRatingManager.cs:41-46`）；另有历史教训「对 `stats` 对象做 Property/Field 反射永远命中失败，会静默退化成哈希伪随机分」（`Scripts/Adapters/WorldBoxReadOnlyAdapter.cs:108-111`）。
9. **`ModifierPipeline` 缓存被非主线程同时重建 → Dictionary 并发更新异常**：`Kingdom.getTaxRateLocal` 会在非主线程被调用；改为锁内构建 + 只读快照发布（`Scripts/Gameplay/ModifierPipeline.cs:43-47, 65-102`）。
10. **`default(Agg).Mult == 0` 陷阱**：首次插入若不显式初始化为 `Mult=1`，整条通道恒为 0（`ModifierPipeline.cs:83-84`）。
11. **`Policies.json`「存在即 return」压制内置定义 → 改为按 id 覆盖合并**：旧实现让 25 条旧版政策替代内置全量定义，且覆盖时丢弃 `LiZhiBonus` 致礼治体系静默失效（`Scripts/Domain/PolicyManager.cs:98-102, 123-130`）。
12. **「JSON 政策 DTO 缺字段」**：`upkeepPct/liZhiBonus` 没进 `PolicyJsonItem` 时，JSON 政策维护费恒 0；注释保留（`PolicyManager.cs:202-203`）。
13. **读档时序：`loadWorld` 时 `World.world` 仍为旧世界**：探针日志 `.runtime/save_hook_probe.log` 实证；若此时同步国名会用旧世界判断「玩家是否手改国名」必然误判；且 `finishMakingWorld` 启动时也触发 → 用 `_pendingNameSync` 区分（`Scripts/Adapters/ZhuluSavePatch.cs:20-29`）。
14. **0.51.2 主菜单「新世界」不触发 `generateNewMap`**：导致 `NewWorld()` 从未执行、`_freshWorld=false`，派系永不生成、新档被当旧档；两处兜底（`ZhuluYearDriverPatch.cs:228-235`；`ZhuluSaveCore.cs:211-221`）。
15. **`MapStats.map_stats` 是 internal 字段**、`CustomDataContainer.dict` 是 internal：必须 `AccessTools.Field` + 公开索引器（`ZhuluSaveCore.cs:407-417`；`KingdomDataExt.cs:7-9`）。
16. **重复 `SpriteTextureLoader.addSprite` 抛重复键异常**：全量注入后各系统又重复注入，单局约 44 次异常 + 冗余读盘；`ZhuluSpriteInjector` 统一去重（`Scripts/Assets/ZhuluSpriteInjector.cs:11-50`）。
17. **命名豁免热路径 1400 次 `hasTrait`/调用**：挂在 `Actor.getName` Postfix 上，是卡顿主因；改为遍历单位自身特质列表（`Scripts/Naming/ZhuluChineseNameService.cs:206-233`）。
18. **`SplitEventsPatch` 默认值自相矛盾**：类注释写「配置 SplitEventsEnabled=false（默认）」（`SplitEventsPatch.cs:9-11`），`ZhuluModConfig.cs:14-17` 的类注释也写「默认 false（禁用）」，但字段初始化却是 `= true; // 阶段2L：默认开启（拦截原版分裂——用户要求全开）`；`default_config.json` 又写 `"BoolVal": false`。**这是代码/配置/注释三方不一致的真实遗留**，实际启动时 NML 配置值为 false 会覆盖为禁用 [归纳]。
19. **科技/开发过程中的「双前缀」**：`KingdomDataExt` 自带 `zlr_` 前缀，调用方又传 `zlr_...` 键导致读出 0；`ZhuluLiZhiService.cs:17`、`ZhuluWarService.cs:34` 均标注「2026-08-15 双前缀 bug 修复」。
20. **「总览/界面误显示」类 bug 的经验化**：游牧国误用东方天命数值恒显 50（`KingdomStateVm.cs:189-193`）；政策/称号口径分裂（[公国国王称伯君] 根因是特质权威与城数阈值表不一致，`RegimeManager.cs:66-69`）；`GetPolicyMultiplier` 0.3~1.6 死代码若乘入会与贤相 1.15/评级 1.35 叠乘爆炸，已删除（`RegimeManager.cs:46-50`）。
21. **`ResetRuntime` 漏重置年度标记导致读更早年份档后系统停摆**：`OrthodoxMandateManager.cs:1982-1985`。`KingdomDataExt` 缓存按年份刷新也会在读档时过期不重建，曾误判「郑朝对应王国已灭亡」（`KingdomDataExt.cs:63-64`）。
22. **`GetRecordsPublic` 返回解析副本，改字段不落盘 → 政绩恒 40、升迁体系整体失效**（`OfficeManager.cs:1010-1012`）。
23. **游牧朝议显示名直接进逻辑层 → 所有游牧朝议效果静默失效**：`FactionPoliticsManager.cs:589-592`。
24. **旧版 `Queue` 同名问题外，还有「动辄全量重算」问题**：`PolicyManager.RehydratePipelineAll` 每 3 秒被调一次导致天命政策稳定度外部加成反复累加爆表（`PolicyManager.cs:1082-1087`）；`ModifierPipeline.RegisterPlan` 每条打日志导致 300+ 条日志卡顿（`ModifierPipeline.cs:117`）。

### 12.2 未竟之处与「不要照抄」清单

- **超大上帝类**：`OrthodoxMandateManager`（2,951 行）同时承担天命数值、朝代史、皇帝史、谥法、LLM 回写、断代史、轨迹、UI 数据源；`PolicyManager`（1,798）、`FactionPoliticsManager`（1,785）、`ZhuluWarService`（1,878）、`OfficeManager`（1,229）、`FamilyRegistry`（1,279）同样大。自研应把「规则/持久化/叙事/视图投影」拆开。
- **字符串键 + 魔法值遍地**：`KingdomDataExt` 的 key 以字符串字面量散落各文件（`"tre"`, `"stability"`, `"heir_id"`, `"zlr_rebel_named"` 等），重构改名无编译期保护；`GetStr/GetLong` 失败静默回默认值，bug 隐蔽。
- **空 catch 覆盖率极高**：`ZhuluGuard.cs:7` 自述「全库约 570 处 catch{} 空吞」；`ZhuluGuard` 只治理了关键路径，大量业务逻辑里仍有 `catch {}`（例如 `ZhuluYearDriverPatch.CityLeaderTick` 行 153-193 整段吞）。
- **`OnModLoad` 的 13 个窗口与 `RegisterLocaleTooltips` 的硬编码中文**：本地化字符串既写在 `LM.AddToCurrentLocale` 又写在 `Locales/zh.json`，没有单一来源。
- **设计文档缺失**：注释中引用的 `docs/` 文件（`修复方案-20261023.md`、`快照SchemaV5设计-20260823.md`、`移出代码存档-称号后缀.md`、`落地改动方案-20261001.md`、`大模型接入新手教程.md`、`AI_KNOWLEDGE_BASE.md`）均不在仓库中，外部读者无法复核设计过程。
- **配置文件有多种「未接线/部分接线」**：`Offices.json`、`UiLayout.json`、`Traits.json.condition` 在代码中未找到显著消费点（见 §9.2、§14），自研不要照搬「双份真相」。
- **README/玩法速览与代码不完全一致**：README 称「15 个子系统」而实际 30+；`逐鹿玩法速览.txt` 称东方受命「净礼治≥8」，与代码一致；但「版本1.3.0」`mod.json` 与 `README` 未提 LICENSE；`FeatureFlags.json` 里 `abdication_enabled:false` 与代码注释「默认 true」不一致；`SplitEventsEnabled` 注释矛盾。
- **数值表遗留 `[PLACEHOLDER]` 标记**：多处常量带 `[PLACEHOLDER] playtest 验证（失败信号：…）`（如 `WarGateway.cs:75`、`CorruptionManager.cs:79`、`FactionPoliticsManager.cs:76`、`TreasuryManager.cs:60`），说明平衡尚未最终定稿。
- **「永恒王朝/战争慢热」是已知结构限制**：`逐鹿玩法速览.txt` 文末明言「注意：城市太少可能出现永恒王朝；一般 100 年后才会战争常态化」；这一来自世界规模与原版扩张/战争网关的相互作用，自研需在早期就设计「低城数国家如何被淘汰/兼并」的兜底。
- **`web/worldbox-like.html` 属于噪声**：与 Mod 无关的 610 行 JS 原型，不应被当作项目的技术栈或架构样本。
- **大文件测试覆盖不均衡**：41 个测试套件集中在纯函数、存档编解码、LLM 客户端/服务、命名/规则；**对 Harmony 补丁本身、Domain 与 `World.world` 的联动、UI 没有任何自动化测试**（`TestRunner.cs` 的 41 个 suite 列表无 Patch 行为测试）；作者靠运行期日志与探针取证。自研若做 Mod 化/热路径扩展，应补充可注入的宿主适配接口用于行为测试。
