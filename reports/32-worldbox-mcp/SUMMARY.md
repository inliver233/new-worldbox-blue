# 32-worldbox-mcp 精炼摘要

- 项目：worldbox-mcp | 来源：https://github.com/fullya99/worldbox-mcp | commit：`e98d4f7`（2026-09-06） | 许可证：MIT
- 技术栈：C# net462 BepInEx 5 插件（纯反射访问 Unity 2022.3.60f1 Mono 游戏 WorldBox 0.51.2）+ Python 3.11 MCP Server（`mcp` 2.x `MCPServer`、httpx）；xUnit + pytest | 规模：187 文件（C# 11,507 行 / Python 3,496 行 / Markdown 3,236 行）
- 架构范式：外部控制面（命令模式 + 反射适配层 + 纯函数策略层 + 多智能体会话层），非游戏 ECS
- 一句话定位：让任意 MCP AI 客户端通过本地 HTTP/反射桥驱动运行中的 WorldBox，29 个工具/6 类，含多智能体角色权限、迷雾、回合与消息总线
- 成熟度：活跃但真机验证滞后（v0.6.0 于 2026-09-05 发布，`docs/compatibility.md:7` 标 🔵 仅静态证据；最后真机 ✅ 为 0.4.0；0.3.0–0.3.3 发布 DLL 无法加载）

## 五大精华

1. **PlayerLoop 注入的主线程调度器**：`MainThreadDispatcher` 把 `Tick` 注入 Unity `PlayerLoop` 的 `Update` 阶段，绕开 BepInEx `MonoBehaviour` 在 `Awake` 后即被销毁的坑；30s 排队 deadline、每帧最多 32 动作、32 个 per-frame job（`Threading/MainThreadDispatcher.cs:94-116`、`280-351`、`69`）。
2. **三原语 + 运行时资产发现**：`invoke_power`/`spawn`/`paint_tile` 配 4 个 `list_*` 与 `capabilities`，运行时反射 `AssetManager` 的 `AssetLibrary<T>`（`list`/`dict`/`get`/`id`，过滤 `$`/`_` 模板），覆盖 ~20 tiles/322 actors/339 powers 而工具面固定 29（`Reflection/AssetCatalog.cs:46-153`；`Commands/Action/InvokePowerCommand.cs:70-155`；`docs/game-api-notes.md:70-115`）。
3. **本仓库反向揭示的 WorldBox 内部对象模型**（第三方反编译笔记，非官方）：`MapBox.instance` 单例 + `width/height/current_world_seed_id` + `WorldTile[,] tiles_map`/`tiles_list`；`WorldTile{main_type,top_type,Height,x,y,_units}`；`units:ActorManager:SimSystemManager`、`kingdoms:KingdomManager`、`cities:CityManager` 均继承 `CoreSystemManager<,>`（`HashSet` 存储 + `IEnumerable` + `Count`）；`Kingdom{id,name,asset(race),king,capital,cities,units,wild,isAlive}`；`City{id,name,kingdom,leader,buildings,units,isRekt}`；`MapStats{population,kingdomsCreated,citiesCreated}`；`Config{paused,worldLoading,current_brush,time_scale_asset,setWorldSpeed}`（`docs/game-api-notes.md:15-183`、`248-267`、`351-361`）。
4. **神力委托选择与脉冲/笔刷合成**：`GodPower` 有 5 个可驱动委托（`click_action`/`click_power_action`/`click_brush_action`/`click_power_brush_action`/`toggle_action`），`PowerDelegateSelector` 纯函数矩阵决定路径，`list_powers` 与 `invoke_power` 共用防漂移；半径经 `Config.current_brush="circ_N"` 注入笔刷并成对恢复；`pulses`+`x2/y2` 合成按住/拖动，25s 软预算+四类停止守护返回部分聚合（`Commands/Action/PowerDelegateSelector.cs:45-94`；`Reflection/BrushAccess.cs:62-109`；`InvokePowerCommand.cs:342-425`、`459-590`）。
5. **线程归属分离与安全边界**：`ICommand.RequiresMainThread` 无默认值；`load_world` 在线程池解析路径/有界读取（拒绝 0 字节特殊文件与 >256MiB、检测撕裂读），只把 `loadMapFromBytes` 编组主线程；HTTP 准入 8 槽（等待 2s）+ 60s 命令兜底；认证、loopback、常量时间 token 比较（`Commands/ICommand.cs:28-55`；`Commands/Control/LoadWorldCommand.cs:40-56`、`93-221`；`SaveFileReader.cs:61-104`；`Http/HttpBridge.cs:515-645`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **三原语动作 + 发现先行 + 能力自省**：动作面固定、内容由运行中注册表决定，错误附带 Levenshtein `did_you_mean`（`mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-153`；`AssetSuggester.cs:12-78`）。
- [Must] **主线程有界调度器**：`PlayerLoop` 注入、`ConcurrentQueue`、每帧动作/job 双 32 上限、排队 deadline 与执行预算分离（`Threading/MainThreadDispatcher.cs:42-471`）。
- [Must] **双层注册表与统一契约**：模板 `AssetLibrary<T>`（`list`/`dict`/`get`）与活体 `CoreSystemManager`（`HashSet`+`IEnumerable`+`Count`）分开；模板/实例不混用（`docs/game-api-notes.md:151-183`、`351-361`；`Reflection/WorldAccess.cs:216-257`）。
- [Must] **安全存档/文件接口**：`GetFullPath` 解析后包含判定、stat-before-open、限大小、撕裂读检测、阻塞 I/O 离帧（`Commands/Control/SavePathResolver.cs:49-142`；`SaveFileReader.cs:43-104`；`LoadWorldCommand.cs:40-56`）。
- [Should] **纯逻辑抽离的无引擎测试 + 发布治理**：26 个无 Unity 依赖文件链接到 net8 测试工程；依赖钉死宿主版本 + lockfile；工具计数由 `gen-docs.py` 生成校验；兼容矩阵区分真机验证（`mod/tests/WorldBoxBridge.Tests/WorldBoxBridge.Tests.csproj:24-52`；`mod/Directory.Packages.props:7-35`；`docs/compatibility.md:3-20`）。

## 避坑与不要照抄 Top 3

- **别把排队 deadline 当看门狗**：只在动作开始前检查，主线程上已开始的阻塞 I/O（如读 FIFO/大文件、`File.ReadAllBytes`）会把游戏冻住且 `LogOutput.log` 无异常；阻塞 I/O 必须留在池线程（`Threading/MainThreadDispatcher.cs:30-35`、`337-341`；`docs/game-api-notes.md:338-347`）。
- **别用 `HttpListener` 或 `IPAddress.Parse("127.0.0.1")` 在 Unity Mono 监听本机端口**：会静默不绑定；需 `TcpListener` + `IPAddress.Loopback`（`docs/game-api-notes.md:276-289`；`Http/HttpBridge.cs:101-117`）。同类：`System.ValueTuple` 在 Mono/net462 不可靠、`GetMethod(name,flags)` 遇重载抛 `AmbiguousMatchException`、`MetaSystemManager` 没有 `getSimpleList()`（`docs/game-api-notes.md:291-306`）。
- **别把依赖升级当无风险**：0.3.0–0.3.3 因 HarmonyX 传递依赖 `MonoMod.Backports` 与 Newtonsoft 13.0.4 的 `JToken.ToString(Formatting)` 重载导致 DLL 根本不加载，`LogOutput.log` 正常只在 `Player.log` 报错；须钉死游戏版本、查 DLL 引用并做真实 `/capabilities` 冒烟（`docs/game-api-notes.md:326-336`；`docs/compatibility.md:10`）。另：权限/回合门晚于准入会让被拒代理占槽（`TODOS.md:174-181`），且 `kingdom_claim` 只过滤读不限制写（`docs/multi-agent.md:138-157`）。

## 独特亮点（其他项目没有的）

- **对闭源 Unity 游戏内部对象模型的逐字段反编译笔记**（`docs/game-api-notes.md`，0.51.2 实测，含 11 条 gotcha、笔刷/速度/委托机制、两套注册表对照），是本仓库对自研 WorldBox-like 最有价值的部分。
- **把“按住鼠标/拖动”合成成 API**：`pulses`+`x2/y2` 每帧一次委托、线性插值、25s 预算、部分聚合与四类停止原因，是对交互式游戏做 AI 接口的独特抽象。
- **多智能体“同一世界”会话层**：4 角色 10 权限位、`RequestContext` 迷雾过滤、回合门（`dismiss_window` 例外）、总线级 seq 游标的有界消息总线、不评分的 objective 指标快照（`Session/Permission.cs:5-60`；`Session/MessageBus.cs:20-161`；`Commands/Meta/ObjectiveStatusCommand.cs:44-116`）。
- **将死路记成可验证债务**：`TODOS.md` 列出“不要重做的五个论证”、真机阻塞四项、不中断 deadline 的残留风险，工程记忆密度高。

## 对自研 WorldBox-like 的关键启示（≤5 条）

1. 网格与环境：采用“`zone×64` 分块 + `WorldTile[,]` 引用网格 + 双层 `main_type/top_type` + 独立 `Height` + `setTileType` 唯一写入口（内部脏标记/邻接重算）”；`TileTypeBase.step_action/step_action_chance` 提示把环境规则数据驱动挂到瓦片资产（`docs/game-api-notes.md:119-145`；`Commands/Action/PaintTileCommand.cs:17-20`）。生成算法在本仓库不可见，需另行研究。
2. 实体与调度：`AssetLibrary<T>` 模板 + `CoreSystemManager`（`HashSet`+`IEnumerable`+`Count`）活体两层；演员用 `current_tile`+tile `_units` 双向引用；自研应补按种族/王国的二级索引避免全量 O(N) 扫描（`WorldAccess.cs:228-257`；`QueryActorsCommand.cs:144-246`）。
3. 宏观历史演化：区分 `alive` 与终身 `MapStats` 计数；王国/城市/单位三层引用与 `wild` 标记；宏观指标只暴露原子事实、评分与叙事交给上层（`GetWorldStateCommand.cs:55-89`；`ObjectiveStatusCommand.cs:70-115`）。
4. 数据驱动/存档/Mod：统一资产库契约 + 运行时发现 + 模板过滤；存档复用游戏原生格式并支持 `bytes_b64`；对外文件接口默认启用路径规范化包含判定、stat-before-open、大小上限、撕裂检测（`AssetCatalog.cs:46-153`；`SaveFileReader.cs:43-104`；`LoadWorldCommand.cs:93-221`）。
5. 性能/并行：所有游戏状态写入收敛到主线程，用“队列 + 每帧预算 + 准入闸 + 执行预算 + 阻塞 I/O 离帧”控制；反射结果全缓存；给 LLM 的渲染输出降采样（`MainThreadDispatcher.cs:280-351`；`HttpBridge.cs:515-645`；`ScreenshotCommand.cs:112-182`）。

## 局限与未验证项

- 本仓库是第三方反射桥，非 WorldBox 源码；`docs/game-api-notes.md` 自述“非权威”，基于 0.51.2 对 v0.1.1 验证（2026-05-16）；引用 `scratch/AssetManager.cs` 不在仓库。
- WorldBox 内部**未记录/不可见**：模拟 tick 频率与系统顺序、世界生成算法、Actor AI/任务/寻路、文化/宗教/村庄/氏族/经济/外交/战争/健康规则、各 `WorldLaws`/Biome/Terraform/Building/Item 库字段、339 个神力具体行为、渲染/地图层实现。
- 待真机确认：`load_world` 路径与 `bytes_b64` 载入、`IsWorldLoading` 预检、`Brush.get(int,string)` 返回类型、`invoke_power` 两处守护；`v0.5.0/0.6.0` 仅静态证据；0.3.0–0.3.3 不可加载。
- 文档与代码不一致：`GetTileCommand` 描述含 `kingdom_id/city_id` 但未返回；`docs/architecture.md:127` 写 `HttpListener` 实为 `TcpListener`；`docs/protocol.md:130` 称 Python 启动时消费 `/capabilities`，实际静态注册。
- 本次精读 85 个文件（全文，台账 88 行），未逐行读测试体、安装/生成脚本实现、workflows 与示例提示词；未运行仓库代码。

## 关键源码路径

- `mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:42-471` — PlayerLoop 调度、排队 deadline、每帧 32 上限、per-frame job
- `mod/src/WorldBoxBridge/Http/HttpBridge.cs:496-729` — 认证/准入/回合门/双分支/60s 兜底/错误映射
- `mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-153` — 统一资产枚举与模板过滤
- `mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:216-257` — `IEnumerable` 枚举活体管理器
- `mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:157-590` — 五委托/笔刷/脉冲/拖动
- `mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:45-94` — 委托选择纯函数矩阵
- `mod/src/WorldBoxBridge/Commands/Control/LoadWorldCommand.cs:40-221` — 线程归属分离与 `bytes_b64`
- `mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-224` — stat-before-open/上限/撕裂读
- `docs/game-api-notes.md:15-183`、`248-361` — WorldBox 对象模型、速度目录、11 条 gotcha
- 配套文档：`reports/32-worldbox-mcp/REPORT.md`（约 1.6 万字）、`APPENDIX.md`、`ESSENCE.md`（15 条）、`READING_LOG.md`、`notes/`（6 篇 Agent Note）

## 置信度与推荐精读指数

- 置信度：**高**（对桥自身架构/代码逻辑，85 个文件全文精读）；对 WorldBox 内部模型为**中**（仅第三方反编译笔记与反射字段，非官方源码）。 | 精读指数：★★★★☆（对做 Unity 沙盒/WorldBox-like 的“外部控制面/AI 调试桥/反射适配/线程调度”是必读参考；对世界生成与 AI 算法价值低） | 原文报告：`reports/32-worldbox-mcp/REPORT.md`（约 16,000 中文字）
