# 32-worldbox-mcp 精华提炼卡（ESSENCE）

> 每条为“消化后的决策知识”而非源码翻译。路径基准 `repos/32-worldbox-mcp/`。共 15 条，前 12 条偏“值得抄”，后 3 条偏“值得警惕/边界”。

### 精华 1：注入 Unity PlayerLoop 的主线程调度器

- **机制**：`MainThreadDispatcher.Bootstrap` 递归查找 `PlayerLoop` 的 `Update` 阶段并追加 `WorldBoxBridgeTick` 子系统，`Tick` 每帧处理 `ConcurrentQueue<PendingAction>` 与 `List<PerFrameJob>`；不依赖 `MonoBehaviour`，插件 `OnDestroy` 故意忽略（`mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:94-116`、`280-351`；`mod/src/WorldBoxBridge/Plugin.cs:108-119`）。原因：WorldBox 0.51.2 上 BepInEx 创建的 `MonoBehaviour` 会在 `Awake` 后不久被销毁，`Update` 静默停止（`docs/game-api-notes.md:286-289`）。
- **设计洞察**：把“跨线程投递游戏工作”绑定到引擎帧表而不是托管组件生命周期，是宿主生命周期不可靠时的稳健解；调度器自身无业务知识，可被任何命令复用。
- **可迁移模式**：`Bootstrap()` 注入 → `RunOnMainThreadAsync(Func<T>)` 一次性动作（TCS + 排队 deadline）→ `RunPerFrameOnMainThreadAsync(Func<bool> step)` 跨帧任务（ConcurrencyGate 限流）；`Tick()` 固定顺序：采样→收新 job→step 旧 job→每帧最多 N 个动作。
- **适用边界与代价**：deadline 只是排队超时，不可中断已开始动作（`MainThreadDispatcher.cs:30-35`、`337-341`）；主线程命令内 `await` 会经 Unity 同步上下文逃出调度器约束（`mod/src/WorldBoxBridge/Commands/ICommand.cs:32-54`）；若其他插件重置 PlayerLoop 会丢失 tick 且 job 槽不归还（`MainThreadDispatcher.cs:76-83`）。
- **对自研落点**：任何 Unity 自研游戏若开放 Mod/调试/AI 控制面，直接抄此调度器；非 Unity 自研则在主循环每帧调用等价 `tick()`，并保留“队列+帧预算+排队超时”三件套。

### 精华 2：双层有界并发闸（准入 8 槽 / 帧任务 32 槽）

- **机制**：`ConcurrencyGate` 封装 `SemaphoreSlim(Capacity, Capacity)`；HTTP 层认证后取准入槽，等待 2s 否则 `503 BUSY`（默认 `max_concurrent_requests=8`，范围 1–32）；调度器 per-frame job 注册前 `TryEnter()` 不等待，满则 `DispatcherSaturatedException`→`503 BUSY`（上限 32，与每帧最多排空 32 动作一致）；HTTP handler 另有 60s `CommandBackstop` 覆盖主线程与线程池两条分支（`mod/src/WorldBoxBridge/Threading/ConcurrencyGate.cs:26-70`；`mod/src/WorldBoxBridge/Http/HttpBridge.cs:70`、`77`、`515-551`、`615-645`；`MainThreadDispatcher.cs:69-84`、`326`）。
- **设计洞察**：两个边界服务两种资源——“在途请求可持有整份存档”与“每帧委托调用时间”；把它们分开而非用一个数推导另一个（60s 兜底可抛弃 job，故 32 必须独立存在），体现显式容量建模。准入放在认证之后、连接读取之后，避免未认证流量与慢连接占槽（`TODOS.md:68-71`）。
- **可迁移模式**：`gate.TryEnterAsync(timeout)` / `gate.TryEnter()` / `gate.Exit()`（非 IDisposable、`Exit` 不匹配时抛异常暴露记账错误）；超时 2s = 客户端 35s − 调度器 30s 余量（`HttpBridge.cs:58-70`）。
- **适用边界与代价**：拒绝路径不回显 `args` 防止 4MB base64 被再次序列化（`HttpBridge.cs:536-549`）；权限/回合门仍在准入之后，被拒者会占槽（`TODOS.md:174-181`）；accept 循环本身无连接上限、`ReadAsync` 无读超时（`TODOS.md:164-173`）。
- **对自研落点**：AI 可调用的任何“重接口”（加载存档、批量生成、地形大范围修改、截图）都应先过准入闸；长任务用独立 job 容量闸；两个上限都要可观测为 `BUSY` 可重试错误。

### 精华 3：三原语动作 + 运行时资产发现（最值得抄的架构决策）

- **机制**：对外只暴露 3 个动作原语——`invoke_power(power_id,x,y,radius?,pulses?,x2?,y2?)` 驱动 `AssetManager.powers` 的 `GodPower`、`spawn(entity_id,x,y,...)` 驱动 `ActorManager.spawnNewUnit`、`paint_tile(x,y,tile_id?,top_id?,radius)` 写 `WorldTile.setTileType/setTopTileType`；4 个 `list_*` 运行时枚举 `AssetManager` 资产库返回合法 id，错误 id 给 Levenshtein `did_you_mean`（`mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:70-155`；`SpawnCommand.cs:40-102`；`PaintTileCommand.cs:37-92`；`Commands/Discovery/ListPowersCommand.cs:66-116`；`AssetSuggester.cs:12-78`）。
- **设计洞察**：把“有什么内容”交给运行中游戏自己的注册表，把“能做什么”收敛为少数语义稳定的原语；内容规模（20 tiles/322 actors/339 powers）与工具规模（29）解耦，游戏更新/Mod 新增无需改工具代码。
- **可迁移模式**：接口 = 3 个动作原语 + N 个 `list_*` 发现 + `capabilities` 实时 schema；资产 id 永远来自发现而非硬编码；`UNKNOWN_ASSET` 带 top-5 编辑距离建议；模板资产（`$`/`_` 前缀）过滤（`AssetCatalog.cs:46-128`）。
- **适用边界与代价**：通用原语无静态类型校验，模型需两步（发现→调用）；并非所有动作可原语化（`spawn` 是单独原语，建筑/物品/terraform 未覆盖，`TODOS.md:242`）；`click_special_action` 不可驱动；错误分类需清晰（`docs/command-reference.md:95-128`）。
- **对自研落点**：设计“神力/技能/指令/调试动作”时统一为带委托或数据的资产表；对外接口保留 3 原语 + 发现 + capabilities；给 AI 的工具说明里写明“先 list 再调用”。

### 精华 4：资产模板库 vs 活体管理器的双注册表

- **机制**：模板在 `AssetManager` 静态 `AssetLibrary<T>`（`list`/`dict`/`get`），活体在 `MapBox.instance` 的 `units`(`ActorManager:SimSystemManager<Actor,ActorData>`)、`kingdoms`(`KingdomManager:MetaSystemManager<Kingdom,KingdomData>`)、`cities`(`CityManager:MetaSystemManager<City,CityData>`；两者都继承 `CoreSystemManager<TObject,TData>`，底层 `HashSet` + 实现 `IEnumerable<T>` 与 `Count`；早期反射 `getSimpleList()` 只对 Sim 支有效导致 `list_kingdoms` 恒 0，修复为统一 `IEnumerable` 枚举 + `Count`（`docs/game-api-notes.md:151-183`、`291-295`、`351-361`；`mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:216-257`）。
- **设计洞察**：同名概念（kingdom/actor/tile）在“模板”与“实例”两侧分离是沙盒/策略游戏的自然模型；遍历接口的统一比类层级的统一更省代码；`SimSystemManager`（逐 tick 对象）与 `MetaSystemManager`（宏观对象）的命名暗示两级更新频率 `[推断]`。
- **可迁移模式**：`AssetLibrary<T>`：`List<T> list` + `Dictionary<string,T> dict` + `get/has/id`；`CoreSystemManager`：`HashSet<T>` + `IEnumerable<T>` + `Count`；活体侧只读投影为 JSON。
- **适用边界与代价**：`GetSimpleList` 每次快照整个集合为 `List<object>`，全局查询 O(N) 无二级索引（`QueryActorsCommand.cs:144-246`）；资产更新若替换库实例或字段类型变化需重启桥；模板过滤依赖 `$`/`_` 约定。
- **对自研落点**：先定义 `Asset` 与 `AssetLibrary<T>` 通用契约，再定义 `SimSystemManager`（高频）与 `MetaSystemManager`（低频）两个基类；对外查询提供分页，避免一次倾倒。

### 精华 5：统一 AssetLibrary 契约与只输出可序列化基础字段

- **机制**：`AssetCatalog.ListAssets(libraryFieldName, extraFields)` 以字段名取 `AssetManager.<lib>`，读 `list` 枚举，按 item 具体类型缓存 `id` 字段，过滤 `$`/`_`，只投影 `string/bool/int/long/float/double/Enum` 的额外字段（`mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-128`、`194-210`、`217-332`）；`Resolve` 优先 `get(string)` 再回退 `dict`（`:274-298`）。
- **设计洞察**：反射访问的复杂度集中在“契约假设”（`list`/`dict`/`get`/`id`）而非每个资产类；明确的可序列化白名单避免把游戏对象图带进 JSON 造成循环引用/爆炸；失败按字段吞掉（`SafeGetValue`）不拖垮列表。
- **可迁移模式**：`ListAssets(libraryFieldName, extraFields)` 返回 `List<Dictionary<string,object?>>`；`LibraryView` 缓存 `FieldInfo/MethodInfo`；`TypeFieldKey` 自定义 struct 替代 ValueTuple；模板前缀过滤统一入口。
- **适用边界与代价**：只序列化基础类型意味着嵌套资产（字典/列表）需单独设计字段路径；库字段缺失时只警告一次并返回空，调用方容易把“空”当“无内容”（`AssetCatalog.cs:170-176`）。
- **对自研落点**：做资产/Mod/调试面板导出时，不要把游戏对象直接丢给 JSON；给每个库写统一枚举投影器与基础类型白名单，并为“缺失/空”提供可区分的错误码。

### 精华 6：GodPower 五委托 + 纯函数选择器，发现与执行同源

- **机制**：`GodPower` 有 `click_action`/`click_power_action`/`click_brush_action`/`click_power_brush_action`/`toggle_action`（`click_special_action` 未驱动），`PowerDelegateFields` 按具体 power 类型缓存字段；`PowerDelegateSelector.Select` 是无 Unity 依赖的纯函数矩阵：有半径时要求 brush 变体并按 power 族优先；无半径时按 click→click_power→brush(MinRadius=1)→toggle 顺序；`list_powers` 用同一选择器（radius=1 与 radius=null 两个探针）推导 `supports_radius`/`is_toggle`（`mod/src/WorldBoxBridge/Commands/Action/PowerDelegateFields.cs:60-111`；`PowerDelegateSelector.cs:45-94`；`ListPowersCommand.cs:74-116`；`docs/game-api-notes.md:193`、`308-316`）。
- **设计洞察**：游戏内的交互输入（鼠标点击）被“委托字段”统一为数据，外部接口便能用一个执行器覆盖数百种能力；把“能力声明”和“执行派发”交给同一决策函数，比维护静态能力表更不易漂移。
- **可迁移模式**：`Snapshot` 结构读委托组；`Select(hasX..., radius)` 纯函数返回 `{Path, BrushRadius}`；列表接口调用探针得出能力位；无可驱动委托时明确 `RejectNoDelegates`/`RejectRadiusUnsupported`。
- **适用边界与代价**：委托优先级是从 `PlayerControl.clickPower` 反推的（`docs/game-api-notes.md:213-215`）；游戏若新增第六种交互字段需改枚举与派发；依赖实时鼠标状态的 power（`finger`）会 NRE，被归类为 `GAME_REJECTED` 而非真实缺陷（`InvokePowerCommand.cs:389-408`）。
- **对自研落点**：若自研有技能/神力/工具系统，把“作用于格子的效果”“作用于格子的区域效果”“全局开关”统一成委托/命令资产，并让能力发现直接调用执行器的选择逻辑。

### 精华 7：笔刷经全局 `Config.current_brush` 传递，半径按需克隆与恢复

- **机制**：笔刷委托只在委托内部按 `Config.current_brush_data` 展开区域，调用方只传被点击格；`Brush.get(int pSize, string pID="circ_")` 克隆 `circ_1` 为 `circ_N` 并重跑 `post_init()` 生成 `BrushData.pos` 偏移数组；桥先 `TryEnsureCircleBrush(radius)`，每次委托调用前设 `Config.current_brush="circ_N"`、`finally` 恢复原值（null 回退 `"circ_5"`），并用独立标志区分“没设过”与“原值为 null”（`docs/game-api-notes.md:203-236`；`mod/src/WorldBoxBridge/Reflection/BrushAccess.cs:62-109`；`InvokePowerCommand.cs:342-425`）。
- **设计洞察**：在无法修改游戏委托签名的前提下，利用“全局当前笔刷”这一可变配置作为隐式参数，把半径注入既有区域效果；恢复原值使合成调用对玩家 UI 透明。`BrushAccess` 不信任 `Brush.get` 返回对象 `id`、只告警不一致，是对未验证 API 的保守工程判断（`TODOS.md:188-197`）。
- **可迁移模式**：`TryEnsureCircleBrush(radius, out brushId)` + `TrySetCurrentBrush(id)` + 保存/恢复 with `finally` + 一次性告警；半径上限 50 对齐游戏 `Brush.getRandom`（`PowerDelegateSelector.cs:25-28`）。
- **适用边界与代价**：依赖全局静态状态，多线程/多玩家同时调用会互相干扰（桥靠全部在主线程串行执行规避）；若 `Brush.get(int,string)` 真实返回 id 与构造名不同，施加范围可能不匹配（已加诊断告警）；`Config.current_brush_data` 为强耦合点，游戏重构即失效。
- **对自研落点**：自研的区域效果最好直接接收半径/形状参数；若必须复用全局笔刷/选择态，封装“保存—设置—恢复”的 RAII/finally 模式并避免跨线程共享。

### 精华 8：脉冲与拖动 = 每帧一次委托 + 线性插值 + 软预算部分聚合

- **机制**：`pulses`（1–200）注册 `RunPerFrameOnMainThreadAsync`，每 Unity 帧调一次委托（≈按住鼠标 60/s）；`x2/y2` 时 `PulsePath.At(index,pulses,x,y,x2,y2)` 按 `t=index/(pulses-1)` 线性插值 `Round` 取整；每步先查四类守护（回合结束/`worldLoading` 或 `tiles_map` 引用变化/25s `PulseRunBudget`/异常），停止时返回 `{pulses_applied, accepted_count, stopped, error_code?, error_message?}` 的部分聚合（`mod/src/WorldBoxBridge/Commands/Action/PulsePath.cs:12-46`；`InvokePowerCommand.cs:38`、`459-590`）。
- **设计洞察**：游戏神力没有“强度”参数，持续效果完全来自输入层重复触发（`docs/game-api-notes.md:237-244`）；把“按住”合成化让 AI 能表达风暴/大雨/拖拽，同时用预算与守护保证长任务不越过调度器/客户端超时，且不丢失已发生的世界变更。
- **可迁移模式**：`PulsePath.MinPulses/MaxPulses`；`At()` 纯函数；`RunPerFrameOnMainThreadAsync(step,onCompleted)`；停止原因枚举 `turn_ended|world_changed|deadline|error`；单次调用走同步路径保持旧响应形状（`accepted/via`）字节级兼容。
- **适用边界与代价**：脉冲节奏绑定 Unity 帧率与 `Time.timeScale`（[推断] 慢动作/加速时实际墙钟耗时与 `pulses/60` 描述可能偏离）；`x2/y2` 需 `pulses>1`；每 job 占一个 32 槽位长达 25s；世界守护只在 step 间检测。
- **对自研落点**：需要“持续施法/拖动刷地形/时间轴连招”时，采用“每帧一步 + 预算 + 部分聚合 + 世界身份检测”的状态机，而不是一次长循环阻塞帧。

### 精华 9：缓存 fail-soft 反射层——规避重载、ValueTuple 与 Mono 生命周期坑

- **机制**：`GameRefs` 以 `ConcurrentDictionary` 缓存 `Type/Method/Field/Property`，缺失记警告一次返回 null；`ResolveParameterless` 枚举重载，避免 `GetMethod(name,flags)` 抛 `AmbiguousMatchException`；`WorldAccess.CachedField/Property/Method` 沿继承链 `DeclaredOnly` 查找、方法按参数类型或零参匹配，键用自定义 `TypeMemberKey` 而非 `ValueTuple`；`CachedMethod` 支持不传参数类型的零参优先（`mod/src/WorldBoxBridge/Reflection/GameRefs.cs:27-167`；`WorldAccess.cs:263-417`）。
- **设计洞察**：面向会改名/混淆/重载的闭源程序集，反射应“按名延迟解析 + 首次缓存 + 失败降级”；Unity Mono/net462 上 `System.ValueTuple` 是真实运行时风险（`docs/game-api-notes.md:297-300`），因此所有键/返回元组都用 `readonly struct`。
- **可迁移模式**：`Ref?.Method(type,"name",flags, typeof(int), typeof(string))`；`TypeMemberKey`；`Read(instance, name)` 先字段后属性；失败只让依赖命令 `GAME_REJECTED`。
- **适用边界与代价**：`GameRefs` 注解称缺失返回 null 时警告“Dependent commands disabled”但 key 不含 `BindingFlags` 且 `FullName` 可能为 null，属于已知缺陷（`TODOS.md:198-206`）；反射每项有开销，需缓存；`Read` 对字段/属性同名情况只取字段。
- **对自研落点**：做游戏内调试桥/Mod 时，反射层按此模式设计，但把 flags 与参数类型纳入缓存键，并统一用自定义去重键结构；把非关键诊断与核心失败分开告警。

### 精华 10：存档安全四件套——解析包含、stat-before-open、大小上限、撕裂检测

- **机制**：`SavePathResolver.ResolveFolder` 对相对名在 `savesRoot` 下 `Path.GetFullPath(Path.Combine(...))` 后做“等于根或带分隔符前缀”的 Ordinal 判定；`SaveFileReader.ReadBounded` 打开前 `FileInfo.Length` 拒绝 0 字节（FIFO/字符设备/`/proc`）与 >256MiB，读取（最多 81,920B 块）后比较 `stream.Length != declared` 抛可重试 `SaveFileChangedException`；`GameSavePaths` 在 `Plugin.Awake` 采样 `Application.persistentDataPath` 存 `volatile` 字段供 HTTP 线程使用（`mod/src/WorldBoxBridge/Commands/Control/SavePathResolver.cs:49-142`；`SaveFileReader.cs:43-224`；`GameSavePaths.cs:23-56`）。
- **设计洞察**：接受外部路径的读取接口必须先回答“是不是普通文件、多大、读完是否完整”，且这些检查要在可能阻塞的 `open` 之前；路径包含性必须按运行时平台规范化后判断，字符串规则会在 Windows 盘符相对路径与跨平台 `/` 上出错。
- **可迁移模式**：`ResolveFolder(folder,root)` 纯函数（根作参数便于测试）；`ReadBounded(path,maxBytes)` 两阶段 stat/open；`SaveFileChangedException` 与 `ArgumentException` 区分可重试/参数错误并映射不同错误码（`LoadWorldCommand.cs:146-173`）。
- **适用边界与代价**：`GetFullPath` 是词法的、不解析 symlink/junction（`SavePathResolver.cs:42-47`）；普通文件读仍无法设超时/取消（`TODOS.md:153-163`）；`MemoryStream` 分块分支在接近上限时有倍数瞬时峰值（`SaveFileReader.cs:114-119`）。
- **对自研落点**：若自研提供存档导入/导出/AI 存档，直接采用“先 stat、再限量读、再校验长度变化、路径规范化包含”的默认实现，并显式区分可重试错误。

### 精华 11：线程归属分离——`RequiresMainThread=false` + `Task.Run` + 60s 兜底

- **机制**：`ICommand.RequiresMainThread` 无默认值，强迫每个命令声明；`HttpBridge.ExecuteCommandAsync` 对 true 分支把 `ExecuteAsync` 投到主线程调度器，对 false 分支 `Task.Run` 交给线程池；两分支同一 60s 兜底，超时返回 504 `MAIN_THREAD_TIMEOUT` 并观察被弃任务的异常；`load_world` 是唯一在非主线程分支里最终调用游戏的命令：路径解析/读档在池线程，仅 `loadMapFromBytes` 经 `RunOnMainThreadAsync` 编组（`mod/src/WorldBoxBridge/Commands/ICommand.cs:24-55`；`Http/HttpBridge.cs:584-645`；`Commands/Control/LoadWorldCommand.cs:40-56`、`196-211`）。
- **设计洞察**：把“命令是否需要帧”作为显式契约而非隐式假设；先让同步段进入独立任务再挂兜底，才能对阻塞的同步 I/O 至少释放准入槽（虽然不能真正解除阻塞）。“False 不是低人一等”：它让阻塞 I/O 离开帧，避免一次坏路径冻死游戏。
- **可迁移模式**：`Task.Run(() => cmd.Execute(args,ctx,ct))` + linked CTS + `Task.WhenAny(task, Task.Delay(60s))` + 对 abandoned task 挂 `OnlyOnFaulted` 观察器；主线程分支不要内联 await 命令任务（防死锁，因为多帧任务在后续 Tick 完成）。
- **适用边界与代价**：60s 只是“释放槽”的兜底，无法中止底层线程；异常/取消的标签曾把取消误报为超时（`TODOS.md:207-214`）；主线程命令若 `await` 会绕开调度器预算。
- **对自研落点**：给每个可被外部调用的命令/动作加显式线程归属声明与默认拒绝；I/O 与游戏状态更新分离；任何长任务都有外部兜底与可取消令牌。

### 精华 12：把“有效暂停”与 UI 阻塞源显式建模

- **机制**：WorldBox 有效暂停 = `Config.paused || ScrollWindow.isWindowActive() || RewardedAds.isShowing()`；`pause/resume` 只写 `Config.paused`；`get_world_state.paused` 用 `MapBox.isPaused()`；`get_ui_state` 返回 `window_active/current_window/config_paused/effective_paused/world_loading`；`dismiss_window` 调 `ScrollWindow.hideAllEvent(false)` 且先读窗口 id 再关闭；启动时写 `Config.disable_startup_window`（`mod/src/WorldBoxBridge/Reflection/GameUiAccess.cs:12-15`、`42-98`、`115-157`；`Commands/Read/UiStateReport.cs:52-67`；`Commands/Control/WindowDismissal.cs:42-65`；`Commands/Read/GetUiStateCommand.cs:48-67`；`Plugin.cs:66-71`）。
- **设计洞察**：在真实游戏里“暂停”往往不是单一布尔量，而是多个阻塞源（弹窗、广告、加载）共同决定；`UiStateReport` 注释指出把缺失符号 coalesce 为“未暂停”是最坏答案（代理会永远轮询不来 tick）——所以保留“游戏有效值优先、否则按文档关系合成”的层级。
- **可迁移模式**：`effectivePaused = gameValue ?? (configPaused || windowActive)`；`WindowDismissal.Run` 先读后关闭并区分 `NothingOpen/Closed/NotSupported`；回合制下 `dismiss_window` 豁免回合限制（`Commands/TurnGate.cs:27-30`）因为它是共享解阻塞。
- **适用边界与代价**：`ScrollWindow.hideAllEvent`、`Config.disable_startup_window` 均为反射假设；若字段为 `readonly`/`const` 则写失败并告警（`GameUiAccess.cs:128-139`）；隐藏窗口会丢用户上下文（桥仅在 AI 需要时调用）。
- **对自研落点**：对外状态接口同时提供“用户意图状态”“阻塞源”“合并有效状态”“加载中”；提供显式解除阻塞命令并将其视为非破坏性操作。

### 精华 13：多智能体会话层——权限位、回合门与有界消息总线

- **机制**：`agents.json` 定义 `scenario/partial_intel/turn_based/turn_order/agents[{id,token,role,kingdom_claim,objectives}]`，缺失或解析失败回退 legacy 单 token God；`Permission` 位掩码（ReadAll/ReadOwnFaction/ActionGlobal/ActionFaction/ControlWorld/AdvanceTime/SendMessage/RecvMessage/SendBroadcast）按角色给默认值；`RequestContext` readonly struct 传身份与迷雾；`TurnGate.IsTurnGated` 只限制 Action/Control（`dismiss_window` 例外），`ActionGlobal` 绕过；`MessageBus` 单锁、总线级单调 `seq`、每收件箱 200 drop-oldest、广播 `*` 扇出除发送者（`mod/src/WorldBoxBridge/Session/SessionLoader.cs:39-199`；`Session/Permission.cs:5-60`；`Session/RequestContext.cs:15-113`；`Commands/TurnGate.cs:14-45`；`Session/MessageBus.cs:20-161`）。
- **设计洞察**：把“多 AI 共玩”建立在会话层而非改游戏：读作用域、动作作用域、宏观控制（ControlWorld）与时间流控（AdvanceTime）分开，观众角色不能推进时间；`kingdom_claim` 明确只过滤读不过滤写（写侧无命令可按王国限制），文档坦承 PvP 领土纪律靠协议与提示而非墙（`docs/multi-agent.md:138-157`）。
- **可迁移模式**：`ctx.Require(Permission.X)` / `RequireAnyOf(mask)`；`Has(Permission)` 与 `HasAnyOf` 区分 AND/OR；`CanSeeKingdom` 四层判断；`objective_status` 只给原始指标不评分（`Commands/Meta/ObjectiveStatusCommand.cs:70-115`）。
- **适用边界与代价**：`kingdom_claim: "auto:N"` 从未解析（`TODOS.md:238-241`）；`FACTION_SCOPE_VIOLATION` 永不抛；`screenshot` 必须要求 `ReadAll` 否则可绕过迷雾；消息不落盘（`docs/multi-agent.md:191`）；权限/回合检查晚于准入占槽。
- **对自研落点**：若计划支持多 AI 导演/玩家或“人类+AI 混合”，可复制这套角色权限矩阵 + 回合门 + 消息游标；但写作用域要在命令层真正接上王国参数，否则不要对外宣称“势力隔离”。

### 精华 14：工程治理三件套——纯逻辑链接测试、依赖钉死、机器生成文档

- **机制**：`mod/tests/WorldBoxBridge.Tests.csproj`（net8，不引用 Mod 工程）用 `<Compile Include>` 链接 26 个零 Unity/BepInEx/Newtonsoft 依赖的源文件，形成 15 个测试类；`mod/Directory.Packages.props` 钉死 `Newtonsoft.Json 13.0.2`、`UnityEngine.Modules 2022.3.60`、`BepInEx.Core 5.4.21` 并提交 `packages.lock.json`；`scripts/gen-docs.py` 从 MCP server 注册表与 C# 源码生成工具计数并 `--check` 进 CI；`docs/compatibility.md` 维护真机验证矩阵（✅/🔵/⚠️/❌），每日对比 Steam build id（基线 `19962337`）（`mod/tests/WorldBoxBridge.Tests/WorldBoxBridge.Tests.csproj:9-52`；`mod/Directory.Packages.props:7-35`；`docs/development.md:86-150`；`docs/compatibility.md:3-20`；`docs/game-api-notes.md:326-336`）。
- **设计洞察**：没有游戏安装也能回归核心决策；把易错分支从命令/HTTP 层抽成纯函数（`PowerDelegateSelector`、`PulsePath`、`TurnGate`、`SavePathResolver`、`SaveFileReader`、`ConcurrencyGate`、`UiStateReport`）既提高可测性又清晰化边界；文档陈述的事实由代码生成，避免“工具数在 6 个文件漂移 3 次”。
- **可迁移模式**：`<Compile Include="..\..\src\...">` 链接清单 + 接口缝（`IGameUiAccess`）；lockfile + `--locked-mode`；`gen-docs.py --write/--check`；兼容矩阵与服务健康响应带 `Assembly-CSharp.dll` SHA256（`VersionDetector.cs:44-64`）。
- **适用边界与代价**：必须手工维护链接清单；反射/UI/截图/真实存档读写/调度器本体仍只能真机验证；0.3.0–0.3.3 发布 DLL 不可加载说明“测试绿”不等于“能在宿主加载”（`docs/compatibility.md:10`、`20`）；`TODOS.md:96-104` 记录治理工具自身产生 29 条误报。
- **对自研落点**：从第一天就把纯逻辑与引擎耦合分开，模块命名清晰（如 `*Selector`/`*Resolver`/`*Gate`）；对 Mod/插件维护“真机验证矩阵”和锁文件；文档中的数量/示例响应由脚本生成。

### 精华 15：值得警惕的反例清单（踩坑与被否路线）

- **机制/证据**：
  - **把阻塞文件 I/O 放进主线程等待排队 deadline**：被否决，因为 deadline 只在动作运行前检查，FIFO/`/dev/zero`/大文件会冻结游戏且日志无记录（`docs/game-api-notes.md:338-347`；本仓库 `notes/rejected/architecture/2026-12-17-main-thread-save-read-relying-on-queue-deadline.md`）。正确做法是把读移出帧并限制大小/类型（`LoadWorldCommand.cs:40-56`；`SaveFileReader.cs:61-104`）。
  - **权限/回合门放在准入之后**：被拒的认证代理仍占槽，可循环占用全部 8 槽（`TODOS.md:174-181`；`HttpBridge.cs:527-578`）。自研应把至少回合门和轻量权限检查提到取槽前。
  - **网关依赖未验证的返回类型**：`Brush.get(int,string)` 返回类型未记录，桥选择不信任返回 id 而只告警（`BrushAccess.cs:62-109`；`TODOS.md:188-197`）——这是保守做法，但也说明外部反射接口的未知处应以“构造值 + 诊断”而非猜测。
  - **用 `HttpListener`/`IPAddress.Parse` 绑定 localhost**：Unity Mono 下静默失败（`docs/game-api-notes.md:276-289`）；自研碰到类似“成功但不可达”优先验证真实监听端口。
  - **依赖升级/发布缺少真机加载验证**：0.3.0–0.3.3 全部 DLL 不可加载（`docs/compatibility.md:10`）；0.5.0/0.6.0 仅静态证据（🔵）。
  - **assume `getSimpleList()` 在所有管理器存在**：`MetaSystemManager` 没有该方法，早期 `list_kingdoms` 恒 0（`docs/compatibility.md:14`；`docs/game-api-notes.md:291-295`）。
  - **文档与代码不一致**：`GetTileCommand` 描述宣称 `kingdom_id/city_id` 但未返回；`protocol.md:130` 称 server 启动时消费 `/capabilities` 与 `server.py:25-61` 静态注册不符——提醒自研以代码与测试为合同，文档需机器校验。
- **设计洞察**：大多数严重问题不是算法错，而是“边界条件 + 进程/线程/生命周期假设 + 未验证外部契约”叠加；最有效的防线是显式容量、显式线程归属、显式真机验证状态与可复现的回归清单。
- **可迁移模式**：维护“踩坑台账（现象→触发条件→根因→规避→锚点）”，像 `docs/game-api-notes.md` 的 11 条 gotcha 一样，随代码同版本更新。
- **适用边界与代价**：这些教训均来自具体宿主（WorldBox 0.51.2/Mono/BepInEx 5），迁移到其他引擎/版本时触发条件需重新验证；保留被否路线文档会增加维护面，但能防止旧路被重走。
- **对自研落点**：在自研项目建立同级 `game-api-notes`/`pitfalls` 文档与发布兼容矩阵；对每个外部依赖/API 的“未确认行为”写清假设与验证方式，而不是靠记忆。
