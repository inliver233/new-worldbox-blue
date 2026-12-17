# 32-worldbox-mcp 深度调研报告：worldbox-mcp

> 说明：本文路径均相对仓库根 `repos/32-worldbox-mcp/`。本仓库**不是** WorldBox 游戏源码，而是第三方“反射桥 + MCP 服务器”：对 WorldBox 内部对象模型的认知全部来自其反编译笔记 `docs/game-api-notes.md` 与命令实现中实际反射的成员；凡笔记未记录的字段/子系统，本文明确标注未验证或以 `[推断]` 给出。README 的宣传口号不作为结论依据。

## 0. 元信息与仓库速览

- **项目 / 仓库 URL / 本地路径**：`worldbox-mcp`，https://github.com/fullya99/worldbox-mcp ，本地 `repos/32-worldbox-mcp`。
- **commit**：`e98d4f7062eb6fe21b590108de6c4545aa158f19`，提交时间 `2026-09-06T16:46:11+02:00`，主题 `Merge pull request #71 from fullya99/docs/close-after-the-review`。本地 git 历史仅 1 个提交，无法从历史回溯演化，只能依赖 `CHANGELOG.md` 与 `TODOS.md`（`TODOS.md:6-12` 称 main 在 `8aad68c`，已发布 `v0.6.0`，0.7.0 仍挂在 release-please PR 中）`[自述]`。
- **规模**（排除 `.git`）：187 个文件；C# 85 个文件、11,507 行（`mod/src` 9,391 行，`mod/tests` 2,116 行）；Python 28 个文件、3,496 行（`server/src` 1,245 行，`server/tests` 1,283 行）；Markdown 32 个文件、3,236 行；JSON 11、YAML 9、TOML 2、csproj/props 4。
- **许可证**：MIT（`LICENSE`，`README.md:206`）。
- **维护状态**：活跃偏审慎。`CHANGELOG.md:11-29` 记录 0.6.0 发布于 2026-09-05；`TODOS.md:8-12` 称 224 个 xUnit 与 84 个 pytest 绿、工具数 29；有 CI、dependabot、release-please 与每日 Steam 构建号监控（`docs/compatibility.md:18-19`，基线 `.github/worldbox-build-baseline.txt:1` 为 build `19962337`）。但 `docs/compatibility.md:7` 明确 0.6.0 状态为 🔵“构建和测试通过、尚未在真实游戏上验证”，0.5.0 亦然；最后一次真机 ✅ 是 0.4.0（macOS，`docs/compatibility.md:9`）。`TODOS.md:44-49`、`TODOS.md:115-125` 反复强调 “live pass” 被缺少游戏安装的硬件阻断。
- **一句话定位**：两段式外部控制桥。`mod/` 是注入 Unity 游戏进程的 BepInEx 5 插件（C# net462），在 `127.0.0.1:8723` 暴露带令牌认证的 HTTP/JSON API，用纯反射读写 WorldBox（0.51.2 / Unity 2022.3.60f1 Mono / `Assembly-CSharp.dll` SHA256 `51d275f0…df6dd69f`，`docs/game-api-notes.md:5-11`）内部对象；`server/` 是 Python 3.11+ MCP 服务器（PyPI `uvx worldbox-mcp`），把 MCP 工具调用转成 `POST /cmd`。共 **29 个工具 / 6 大类**，其中 28 个 C# `ICommand`（`PauseCommand.cs` 一个文件含 pause/resume 两个命令）+ `/capabilities`（`docs/architecture.md:67-76`；`Plugin.cs:153-203`）。v0.3 起含多智能体会话层：4 种角色、权限位掩码、战争迷雾、回合制、消息总线、目标记分板（`docs/multi-agent.md:1-29`）。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

对 AI 客户端而言，闭源 Unity 游戏 WorldBox 没有可供脚本调用的 API。项目把控制面拆成三个地址空间、两道边界（`docs/architecture.md:3-35`）：

1. **AI 客户端 ↔ Python MCP Server**：MCP stdio / Streamable HTTP 协议，任意支持 MCP 的客户端可复用同一 server。
2. **Python MCP Server ↔ 游戏内 C# 插件**：`127.0.0.1:8723` 的 HTTP/JSON。插件必须在 `worldbox.exe` 进程内才能触达 `Assembly-CSharp`；Python 保持普通进程，易通过 PyPI 分发、无 Unity 负担（`docs/architecture.md:91-96`）。
3. **插件内部**：HTTP 线程 → 会话/权限 → 主线程调度器 → 反射命令。

设计目标在代码中可验证为四条不变量（`docs/architecture.md:123-128`）：Unity API 只在主线程调用；认证先于一切工作；只绑定回环地址；**不静态绑定任何游戏类型**，反射查找失败只禁用受影响命令，其余继续服务。注意“survives game updates”是 `README.md:174` 的表述，机制上是 fail-soft 降级而非兼容保证：类型/成员缺失时记日志并返回 null，命令报 `GAME_REJECTED` 或空结果（`Reflection/GameRefs.cs:34-51`，`Reflection/WorldAccess.cs:9-18`）。

### 1.2 顶层模块图与目录职责

```
┌────────────┐  MCP stdio/HTTP  ┌───────────────────────┐  HTTP 127.0.0.1:8723  ┌──────────────────────────────────────┐
│ AI client  │─────────────────▶│ server/ (Python)      │──────────────────────▶│ mod/ WorldBoxBridge (BepInEx C#, net462) │
│ (多条连接) │                  │ server.py build_server│  Bearer / X-WB-Token  │  HttpBridge (TcpListener + 手写HTTP)    │
└────────────┘                  │ client.py httpx       │                       │   ├─ 认证 → RequestContext(角色/权限)   │
                                │ tools/{meta,discovery,│                       │   ├─ 准入 ConcurrencyGate(默认8,2s)     │
                                │ action,read,control,  │                       │   ├─ TurnGate(回合制) → CommandRegistry  │
                                │ bus}.py               │                       │   └─ 主线程调度器(PlayerLoop Update)    │
                                │ config.py 自动发现cfg │                       │        ├─ 队列≤32/帧, 排队deadline 30s   │
                                └───────────────────────┘                       │        └─ PerFrameJob≤32 (pulses)       │
                                                                                │  命令 Commands/{Meta,Discovery,Action,  │
                                                                                │  Read,Control,Bus,Health} → 反射层      │
                                                                                │  Reflection/{GameRefs,WorldAccess,      │
                                                                                │  AssetCatalog,BrushAccess,GameUiAccess, │
                                                                                │  GameSpeedAccess,VersionDetector}       │
                                                                                │  Session/{AgentRegistry,TurnOrder,      │
                                                                                │  MessageBus,SessionLoader,Permission}   │
                                                                                └──────────────────────────────────────┘
```

| 路径 | 职责 | 证据锚点 |
|---|---|---|
| `mod/src/WorldBoxBridge/Plugin.cs` | BepInEx 入口，`Awake` 装配全部组件并注册 28 命令；`OnDestroy` 故意忽略、`OnApplicationQuit` 才释放 | `Plugin.cs:34-106`、`Plugin.cs:108-133` |
| `mod/src/WorldBoxBridge/Http/` | 原始 `TcpListener` + 手写 HTTP/1.1 解析、路由、认证、准入、回合门、60s 兜底 | `HttpBridge.cs:20-36`、`HttpBridge.cs:410-729` |
| `mod/src/WorldBoxBridge/Commands/` | 每命令一文件；`ICommand` 契约含 `Name/Category/Description/ArgsSchema/RequiresMainThread/ExecuteAsync` | `Commands/ICommand.cs:13-67` |
| `mod/src/WorldBoxBridge/Reflection/` | 缓存、fail-soft 的反射访问 | `Reflection/GameRefs.cs:1-168` 等 |
| `mod/src/WorldBoxBridge/Session/` | 代理注册表、角色权限、回合顺序、消息总线、`agents.json` 加载、目标 | `Session/SessionLoader.cs:37-200` |
| `mod/src/WorldBoxBridge/Threading/` | PlayerLoop 注入的主线程调度器；通用 `ConcurrencyGate` | `Threading/MainThreadDispatcher.cs:42-471`、`Threading/ConcurrencyGate.cs:26-70` |
| `server/src/worldbox_mcp/server.py` | MCP `MCPServer` 工厂，注册 6 类工具 | `server.py:25-61` |
| `server/src/worldbox_mcp/client.py` | `httpx.AsyncClient` 封装，Bearer 头、统一错误解码、35s 超时 | `client.py:25-129` |
| `server/src/worldbox_mcp/config.py` | 配置解析：环境变量 → 查找 Steam 安装目录 → 读 `BepInEx/config/WorldBoxBridge.cfg` | `config.py:1-11`、`config.py:65-106` |
| `server/src/worldbox_mcp/tools/*.py` | meta/discovery/action/read/control/bus 工具定义 | 见 `tools/*.py` |
| `docs/game-api-notes.md` | 0.51.2 反编译笔记（**全文最重要的 WorldBox 内部模型来源**） | `docs/game-api-notes.md:1-361` |
| `mod/tests` | xUnit net8，链接 26 个无 Unity 依赖的纯逻辑源文件成 15 个测试类 | `WorldBoxBridge.Tests.csproj:9-52` |

### 1.3 一次典型调用的数据流

`docs/architecture.md:130-146` 给出 9 步，与代码一致：

1. MCP 客户端发 `tools/call`；Python 工具函数（如 `tools/read.py:42-43`）调 `client.call("get_world_state")`。
2. `BridgeClient._request` 注入 `Authorization: Bearer <token>`，`POST /cmd`，默认超时 35s（`client.py:25`、`client.py:100-104`）。
3. `HttpBridge.RouteAsync` 先查 `enabled`，再 `Authenticate`（Bearer 优先，回退 `X-WB-Token`，`HttpBridge.cs:415-457`、`HttpBridge.cs:848-876`）→ `AgentRegistry.TryAuthenticate` 常量时间比较（`Session/AgentRegistry.cs:38-70`）→ `RequestContext`。
4. `ExecuteCommandAsync` 查 `CommandRegistry`，在认证**之后**取准入槽（`ConcurrencyGate`，默认 8 槽，等 2s 否则 `503 BUSY`，`HttpBridge.cs:515-551`）。
5. 回合门：`turn_based` 且命令属 Action/Control 且非 `dismiss_window` 且无 `ActionGlobal` 时校验当前回合（`HttpBridge.cs:560-578`、`Commands/TurnGate.cs:27-44`）。权限门在命令体内第一行 `ctx.Require(...)`（如 `ActionPermissions.cs:16-39`）。
6. `RequiresMainThread == true` 的命令把 `ExecuteAsync` 投递到 `MainThreadDispatcher.RunOnMainThreadAsync`；`false` 的命令走 `Task.Run` 在线程池执行（`HttpBridge.cs:584-613`）。
7. 下一 Unity 帧，调度器 `Tick` 弹出动作执行，`RequestContext` 在作用域内做权限与迷雾过滤；命令返回 `Task<object?>`。
8. handler 在帧外 `await` 该任务，外加 60s `CommandBackstop`（`HttpBridge.cs:615-645`），序列化 `{ok, result, tick}`（`HttpBridge.cs:763-776`）。
9. Python 返回 MCP 结果；`screenshot` 把 base64 拆成 MCP `ImageContent` + `TextContent` 两块（`tools/read.py:135-149`）。

### 1.4 WorldBox 内部架构推断图（核心模拟层 vs 表现层）

以下图把 `docs/game-api-notes.md` 与各命令反射到的符号按“静态模板 / 运行时模拟 / 控制与配置 / 表现与交互”四层归位。**实线节点为笔记或代码中有明确符号证据，标 `[推断]` 的节点仅由命名/字段间接推出，未见具体成员**：

```
┌───────────────────────────── 表现与交互层（Presentation） ─────────────────────────────┐
│  ScrollWindow（窗口栈：isWindowActive/getCurrentWindow/screen_id/hideAllEvent）        │
│  PlayerControl（鼠标点击 → clickPower → 委托选择；first_pressed_type；click_interval）│
│  ScreenCapture（截图，主线程）   SmoothLoader（异步生成/载入，Config.worldLoading）    │
│  [推断] 地图渲染/UI面板/Kingdom面板/Clan面板（由 power 字段 show_in_*_panel 反推）      │
└────────────────────────────────────────────────────────────────────────────────────────┘
                                   ▲ 读取/调用
┌───────────────────────────── 控制与配置层（Config / Services） ──────────────────────────┐
│  Config（paused、worldLoading、time_scale_asset、current_brush/_data、                 │
│          disable_startup_window、setWorldSpeed）                                       │
│  SaveManager（saveWorldToDirectory / loadMapFromBytes）                                │
│  Brush / BrushData（pos 偏移数组、circ_N 生成）  AssetManager（约150个静态资产库）      │
└────────────────────────────────────────────────────────────────────────────────────────┘
                                   ▲ 资产查找 / 被持有
┌───────────────────────────── 静态模板层（Assets，数据驱动） ────────────────────────────┐
│  AssetLibrary<T>{List<T> list; Dictionary<string,T> dict; get/has; total_items}         │
│  ├ TileType / TopTileType（TileTypeBase：step_action、unit_death_action、颜色/高度带/群系）│
│  ├ ActorAsset（race/subspecies/asset_type/base_health/base_damage/base_speed/          │
│  │              water_walking/kingdom_id_wild）                                         │
│  ├ GodPower（click_action/click_power_action/click_brush_action/                        │
│  │            click_power_brush_action/toggle_action/click_special_action）             │
│  ├ KingdomAsset（实际作种族定义）  BiomeLibrary  TerraformLibrary  BuildingLibrary      │
│  ├ ItemLibrary / ProjectileLibrary / EffectsLibrary / SpellLibrary / DisasterLibrary    │
│  └ WorldTimeScaleAsset（multiplier/ticks/conway_ticks/sonic/render_skip）              │
└────────────────────────────────────────────────────────────────────────────────────────┘
                                   ▲ 实例化 / 引用
┌───────────────────────────── 核心模拟层（Simulation） ─────────────────────────────────┐
│  MapBox : MonoBehaviour（static instance/width/height/seed）                           │
│   ├ WorldTile[,] tiles_map + WorldTile[] tiles_list                                    │
│   │    WorldTile{main_type, top_type, Height, x, y, _units[]}                          │
│   │    [推断] 逐格环境步进（TileTypeBase.step_action/step_action_chance）              │
│   ├ units : ActorManager : SimSystemManager<Actor, ActorData>（CoreSystemManager 基类，  │
│   │    HashSet 存储，IEnumerable+Count）                                                │
│   │    Actor{asset, kingdom, current_tile, isAlive(), getName()}  [推断] AI/移动/战斗   │
│   ├ kingdoms : KingdomManager : MetaSystemManager<Kingdom, KingdomData>                │
│   │    Kingdom{id,name,asset,king,capital,cities,units,wild,isAlive()}                │
│   ├ cities : CityManager : MetaSystemManager<City, CityData>                           │
│   │    City{id,name,kingdom,leader,buildings,units,isRekt()}                           │
│   ├ map_stats : MapStats{population,kingdomsCreated,citiesCreated,...}                 │
│   ├ world_laws : WorldLaws  [推断] 世界级规则开关                                       │
│   └ era_manager.getCurrentAge() → WorldAgeAsset  [推断] 时代演进                       │
│  World（静态别名）：world => MapBox.instance，world_era => 当前时代                     │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

层次判读：**核心模拟层**是以 `MapBox` 为唯一入口、以 `tiles_map` 网格与两个 `CoreSystemManager`（`Sim` 演员 / `Meta` 王国城市）为状态容器、以 `AssetManager` 模板为配置的经典 OOP+数据驱动结构；**表现层**通过 `ScrollWindow` 与 `PlayerControl` 直接冻结/驱动同一 `Config` 与 `MapBox`，没有独立的“模拟世界→视图模型”边界 `[推断]`：`isWindowActive()` 直接参与有效暂停、`clickPower` 直接回调 `GodPower` 委托、`current_brush` 是 `Config` 全局静态。`[推断]` 这意味着游戏是“UI 与模拟共享可变全局状态”的强耦合架构，外部桥之所以必须把所有访问压到主线程，正源于这种共享可变状态而非单纯 Unity API 限制。对自研的启示：若希望外部控制面/AI 代理安全并发，至少应把“有效暂停/速度/笔刷”等交互状态收拢到一个显式 `GameControl` 服务，并把模拟步进与渲染帧解耦（本项目桥用“排队 deadline + 每帧预算 + 主线程调度”弥补了游戏侧的缺失）。

### 1.5 端到端调用链示例（输入/事件 → 状态变更 → 渲染/存档）

**链 A：`worldbox_invoke_power(power_id="fire", x, y, radius=5, pulses=30, x2, y2)`（主线程事件驱动的跨帧世界变更）**

1. **输入**：MCP 客户端调用工具；`server/src/worldbox_mcp/tools/action.py:54-72` 组装 `{power_id,x,y,radius,pulses,x2,y2}` → `BridgeClient.call` 加 Bearer 头 `POST /cmd`（`client.py:75-105`）。
2. **认证与会话**：`HttpBridge.RouteAsync` → `Authenticate` 取 `Agent` → `Session.ContextFor` 生成 `RequestContext(agent, scenario, partialIntel)`（`HttpBridge.cs:424-434`、`848-861`；`Session/Session.cs:58`）。
3. **准入与门禁**：`ExecuteCommandAsync` 取 `ConcurrencyGate` 槽（2s 超时，`HttpBridge.cs:527-551`）；`TurnGate` 检查回合（`HttpBridge.cs:560-578`）；命令第一行 `ctx.Require(ActionPermissions.InvokePower)` 要求 `ActionGlobal`（`InvokePowerCommand.cs:165`；`ActionPermissions.cs:30`）。
4. **主线程开始执行**：因 `RequiresMainThread=true`，`RunOnMainThreadAsync` 入队（`HttpBridge.cs:584-597`）；下一帧 `MainThreadDispatcher.Tick` 弹出执行 `ExecuteAsync`。
5. **参数校验与资产解析**：校验 radius 1–50、pulses 1–200、x2/y2 成对（`InvokePowerCommand.cs:180-234`）；`AssetCatalog.Resolve("powers","fire")` 走 `AssetManager.powers.get("fire")` 反射（`AssetCatalog.cs:131-143`、`274-298`）；`PowerDelegateFields.Read` 读出 `click_brush_action` 等 5 个委托（`PowerDelegateFields.cs:60-70`）；`PowerDelegateSelector.Select(... radius=5)` 选 `ClickBrushAction` 或 `ClickPowerBrushAction`（`PowerDelegateSelector.cs:54-67`）。
6. **笔刷准备**：`BrushAccess.TryEnsureCircleBrush(5)` 反射调用 `Brush.get(5, "circ_")`，游戏内部克隆 `circ_1` 为 `circ_5` 并重建 `BrushData.pos`（`BrushAccess.cs:78-109`；`docs/game-api-notes.md:219-222`）。
7. **注册跨帧任务**：返回 `RunPerFrameOnMainThreadAsync(...)`（`InvokePowerCommand.cs:476-590`），`JobSlots.TryEnter` 占一个 per-frame 名额（上限 32）；HTTP handler 在帧外 await 该 Task，带 60s 兜底。
8. **逐帧状态变更**：此后每一 Unity 帧，`Tick` 的 `ActiveJobs` 段调用 `step`：检查回合/`worldLoading`/`tiles_map` 引用/25s 预算 → `PulsePath.At` 插值出本帧 tile（`PulsePath.cs:35-45`）→ `DoPulse` 先读并保存 `Config.current_brush`，写 `Config.current_brush="circ_5"`（setter 同步更新 `Config.current_brush_data`），`DynamicInvoke` 委托，`finally` 恢复原笔刷（`InvokePowerCommand.cs:360-425`）。委托内部遍历 `BrushData.pos` 偏移，对每个偏移格执行火效果（`docs/game-api-notes.md:207-215`）。
9. **世界状态落地**：火效果修改 `WorldTile` 的 `main_type/top_type`、可能生成/杀死 `Actor`、更新 `MapStats` 与 `ActorManager/KingdomManager` 状态（由游戏内部处理，桥不介入）；若世界被 `generate_world/load_world` 替换，数组引用变化使任务提前以 `world_changed` 终止（`InvokePowerCommand.cs:497-507`）。
10. **完成与聚合**：30 次脉冲完成或提前停止后，`onCompleted` 组装 `{power_id,x,y,pulses,pulses_applied,accepted_count,via,...,stopped?}`（`InvokePowerCommand.cs:556-588`），`HttpBridge.SuccessResponse` 加信封 `tick=MainThreadDispatcher.LastTick`（Unity 帧号）返回（`HttpBridge.cs:763-776`）。
11. **渲染/观察/存档**：世界变化由 Unity 自身渲染循环在后续帧绘制；AI 随后可调 `worldbox_screenshot`（主线程 `ScreenCapture.CaptureScreenshotAsTexture` → 降采样 → JPEG → base64，`ScreenshotCommand.cs:112-150`）或 `worldbox_get_world_state`/`get_tile` 读新状态；若要持久化，`worldbox_save_world(folder)` → `SavePathResolver` 解析 → `SaveManager.saveWorldToDirectory` 在主线程把世界序列化写入 `<persistentDataPath>/saves/<folder>/map.wbox`（`SaveWorldCommand.cs:79-149`）。整条链体现了“HTTP 线程只做 I/O 与编排、所有状态变更集中在主线程帧内、世界替换以引用身份检测、观察/存档走独立命令”的闭环。

**链 B：`worldbox_paint_tile(x,y,tile_id="lava0",radius=10)`（单帧批量写网格）**

`tools/action.py:116-128` → `POST /cmd` → 认证/准入/回合门 → 主线程 `PaintTileCommand.ExecuteAsync`：`ctx.Require(ActionGlobal)`（`PaintTileCommand.cs:100`）→ 预校验 `tiles`/`top_tiles` 资产存在（`120-135`）→ 读 `MapBox.width/height`（`137-146`）→ `for dy=-r..r, dx=-r..r` 且 `dx²+dy² <= r²` 的欧氏圆盘循环，`GetTileAt` 取 `tiles_map[x,y]`（`WorldAccess.cs:168-189`）→ 反射调用 `WorldTile.setTileType("lava0")`，游戏内部做资产查找、脏标记、邻接重算、统计更新（`PaintTileCommand.cs:156-202`）→ 返回 `{center, radius, tile_id, top_id, painted, skipped}`。下一次渲染帧游戏按新的 `main_type`/`top_type` 重绘地块；`get_tile` 读取 `tile.main_type.id`/`top_type.id`/`Height`/`_units` 立即可见（`GetTileCommand.cs:70-109`）；`save_world` 把新网格写入存档。

### 1.6 全模块覆盖表（顶层目录/模块逐行）

| 模块/顶层目录 | 职责 | 关键文件（行数） | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `mod/src/WorldBoxBridge/`（插件根） | BepInEx 入口与装配 | `Plugin.cs`(206)、`BridgeConfig.cs`(117)、`PluginInfo.cs`(18)、`AssetSuggester.cs`(79) | 是（全文） | `Awake` 顺序装配 dispatcher/config/version/reflection/session/registry/http；`OnDestroy` 忽略；ConfigFile 绑定 + token 自动生成 + loopback 断言；Levenshtein 建议 | 启动期一次性采样主线程 API（`persistentDataPath`）；配置热重载与仅启动读项的区分；错误建议器 |
| `mod/src/WorldBoxBridge/Http/` | 传输、认证、准入、回合门、兜底、错误信封 | `HttpBridge.cs`(910)、`ErrorCode.cs`(37)、`ErrorEnvelope.cs`(81) | 是（HttpBridge/ErrorCode 全文；ErrorEnvelope 仅通过调用点） | `TcpListener` + 手写 HTTP/1.1（无 keep-alive/chunked/压缩）；认证→路由→准入（8 槽/2s）→回合门→双分支调度→60s 兜底；统一 `{ok,error}` | 同进程控制面传输选型、准入 gate 位置、`/capabilities` 自省、结构化错误码 |
| `mod/src/WorldBoxBridge/Commands/` | 28 命令（6 类）+ 注册表 + 回合门 | `ICommand.cs`(67)、`CommandRegistry.cs`(35)、`TurnGate.cs`(45)、`HealthCommand.cs`(64)，`Action/`(InvokePower 646、Spawn 285、PaintTile 254、PowerDelegateFields 112、PowerDelegateSelector 95、PulsePath 46、ActionPermissions 39)，`Read/`(QueryActors 248、Screenshot 183、ListKingdoms 118、GetTile 114、ListCities 113、GetWorldState 92、ScreenshotScaler 83、UiStateReport 69、GetUiState 68)，`Control/`(SaveFileReader 224、LoadWorld 222、SavePathResolver 210、SaveWorld 151、GenerateWorld 149、SetSpeed 140、Pause 96、WindowDismissal 65、GameSavePaths 60、DismissWindow 59)，`Discovery/`(ListPowers 132、ListSpeeds 68、ListActors 53、ListTiles 50)，`Meta/`(ObjectiveStatus 117、TurnAdvance 83、WhoAmI 72、SessionInfo 64)，`Bus/`(SendMessage 123、RecvMessages 102) | 是（除 WhoAmI/SessionInfo/TurnAdvance 全文、ErrorEnvelope 外基本全文） | 一命令一文件，`Name/Category/Description/ArgsSchema/RequiresMainThread/ExecuteAsync`；发现先行 + 三原语；笔刷/脉冲/切换委托；有界存档读取与路径解析；权限在命令首行 | 命令契约、动作原语化、纯函数策略层、安全文件接口、部分聚合返回 |
| `mod/src/WorldBoxBridge/Reflection/` | 缓存 fail-soft 反射层 | `WorldAccess.cs`(418)、`AssetCatalog.cs`(333)、`BrushAccess.cs`(195)、`GameRefs.cs`(168)、`GameUiAccess.cs`(158)、`GameSpeedAccess.cs`(63)、`VersionDetector.cs`(65)、`IGameUiAccess.cs`(29) | 是（全文） | `ConcurrentDictionary` 类型/成员缓存；`TypeMemberKey`/`TypeFieldKey` 替代 ValueTuple；继承链 `DeclaredOnly` 查找；`IEnumerable` 枚举管理器；`LibraryView` 按库缓存 | 反射层缓存键设计、`IEnumerable` 统一遍历、接口缝（IGameUiAccess）、fail-soft 降级、版本指纹 |
| `mod/src/WorldBoxBridge/Session/` | 多智能体会话、角色权限、回合、消息总线、目标 | `SessionLoader.cs`(200)、`MessageBus.cs`(171)、`RequestContext.cs`(113)、`AgentRegistry.cs`(89)、`TurnOrder.cs`(78)、`Session.cs`(68)、`Permission.cs`(60)、`Objective.cs`(55)、`Agent.cs`(31)、`AgentRole.cs`(26) | 是（除 Objective.cs 正文外） | `agents.json` 多场景加载/回退 legacy；`[Flags]` 权限位；`RequestContext` readonly struct；回合锁；单锁有界消息总线 + 全局 seq 游标 | 多 AI 玩家/导演的角色权限模型、读写作用域分离、消息游标、配置驱动场景 |
| `mod/src/WorldBoxBridge/Threading/` | 主线程调度与并发闸 | `MainThreadDispatcher.cs`(471)、`ConcurrencyGate.cs`(70)、`DispatcherSaturatedException.cs`(19) | 是（全文） | PlayerLoop Update 注入；`ConcurrentQueue` + 主线程 `List`；每帧 32 动作/32 job；30s 排队 deadline；60s handler 兜底 | 调度器全部设计（见 §2/§8） |
| `mod/tests/WorldBoxBridge.Tests/` | 无游戏 xUnit 测试 | 15 个 `*Tests.cs`、`WorldBoxBridge.Tests.csproj` | 部分（csproj 全文 + 测试文件名与用例计数来自 TODOS；未逐个读测试体） | 链接 26 个纯逻辑源文件到 net8；Test 项目不引用 Mod 项目 | 纯逻辑抽离 + 链接源码测试策略 |
| `mod/`（工程配置） | 构建/依赖治理 | `Directory.Packages.props`(37)、`WorldBoxBridge.csproj`(33)、`Directory.Build.props`、`NuGet.config`、`packages.lock.json` | 部分（前两者全文；NuGet.config/Directory.Build.props 未读） | 中央包版本、Unity 版本钉死、lockfile 锁定、`-warnaserror` | 依赖与宿主版本对齐的纪律 |
| `server/src/worldbox_mcp/` | Python MCP 服务器（PyPI） | `config.py`(175)、`tools/read.py`(149)、`client.py`(129)、`tools/action.py`(128)、`tools/control.py`(120)、`__main__.py`(113)、`tools/meta.py`(105)、`errors.py`(77)、`tools/discovery.py`(73)、`server.py`(61)、`tools/bus.py`(58)、`transport.py`(41)、`__init__.py`、`resources/__init__.py`、`py.typed` | 是（除 `__init__.py`/`resources` 与 bus.py 仅检索调用名外基本全文） | `MCPServer` 工厂 + 6 类工具注册；httpx 异步客户端（35s）；环境变量/Steam 目录/cfg 自动发现；`BridgeError(ToolError)` 让模型看到 `[CODE] message + Did you mean` | 薄 MCP 适配层、配置发现、错误友好化、镜像/HTTP 双传输 |
| `server/tests/` | pytest 单元/集成/e2e | `tests/conftest.py`、`unit/*`、`integration/test_health_against_fake_bridge.py`、`e2e/test_smoke.py` | 部分（文件名/结构来自文档；e2e 仅见 grep 命中） | fake bridge 集成测试；e2e 需真实游戏与 `--run-e2e` | 假桥集成测试模式 |
| `docs/` | 对外文档站点（mkdocs） | `game-api-notes.md`(361)、`development.md`(314)、`multi-agent.md`(263)、`protocol.md`(205)、`architecture.md`(154)、`command-reference.md`(145)、`index.md`(48)、`compatibility.md`(27)、`install/*` 8 篇未读 | 是（除 install/*、changelog.md、contributing.md、development 150 行后未读） | 反编译笔记、协议契约、兼容矩阵、多智能体手册、开发流程 | 把宿主内部 API 发现沉淀成可检索笔记；文档与代码校验 |
| `examples/` | 客户端配置、提示词、冒烟脚本 | `scenarios/ecology_smoke.py`(174)、`scenarios/multi-agent/pvp_smoke.py`、`prompts/*.md` 4 篇、`client-configs/*` 6 个 | 部分（仅 ecology_smoke.py 全文；其余未读） | 通过 MCP/桥命令走完整 agentic 循环：观察→发现→造地形→生成→触发→等待→再观察→截图 | 以“脚本化代理流程”作为端到端验收 |
| `scripts/` | 安装、开发、文档生成 | `gen-docs.py`、`install-mod.ps1`、`install-mod.sh`、`dev-setup.ps1`、`verify-install.ps1` | 否（仅经文档描述了解职责与行文引用） | 生成并校验 6 处工具计数与示例响应；下载 BepInEx+Mod 并生成 token | 单一事实来源的文档生成与 CI 检查 |
| `.github/` | CI/CD、兼容监控、issue 模板 | `workflows/{ci,compat-check,docs,release}.yml`、`worldbox-build-baseline.txt`(1)、`dependabot.yml`、`ISSUE_TEMPLATE/*` | 部分（仅 baseline 文本；workflow 行为据 CLAUDE.md 与 compat-check 文档描述） | CI 多平台 + 锁定还原 + csharpier/ruff；每日 Steam build id 对比；release-please 发布 + Mod ZIP 附件 | 宿主更新监控与发布治理 |
| 根目录 | 说明与协作文档 | `README.md`(208)、`CLAUDE.md`(164)、`TODOS.md`(247)、`CHANGELOG.md`(246，读了前 90 行)、`LICENSE`、`CONTRIBUTING.md`、`SECURITY.md`、`mkdocs.yml` | 部分（前四者为主；其余未读） | `CLAUDE.md` 约定、`TODOS.md` 现状/债务/未承诺、CHANGELOG 由 release-please 生成 | “Pick up here + 债务 + 阻塞项”式项目记忆文件 |

## 2. 核心模拟循环与时间调度

本仓库不包含 WorldBox 的模拟循环，但通过反射笔记与桥代码可以还原**它附着的时间控制面**与 **桥自己的帧调度器**，两者对自研 Unity 类项目都有直接参考价值。

### 2.1 桥的帧调度器：注入 PlayerLoop 而非 MonoBehaviour

- `MainThreadDispatcher.Bootstrap` 取 `PlayerLoop.GetCurrentPlayerLoop()`，递归找到 `Update` 阶段，把自定义子系统 `WorldBoxBridgeTick`（`updateDelegate = Tick`）追加为其最后一个子节点，再 `SetPlayerLoop`（`Threading/MainThreadDispatcher.cs:91-116`、`357-394`）。
- 原因（`MainThreadDispatcher.cs:18-28`；`docs/game-api-notes.md:286-289`）：在 WorldBox 0.51.2 上，BepInEx 在 `Awake` 创建的 `MonoBehaviour` 即使挂到 `DontDestroyOnLoad` 也会在不久后被静默销毁，`Update()` 停摆且无异常；PlayerLoop 表项属于引擎帧循环，不随 GameObject 生命周期消失。插件 `Plugin.OnDestroy` 因此故意不释放桥，靠 `HttpBridge._alive` 静态锚和非后台 accept 线程自我保活（`Plugin.cs:108-119`、`HttpBridge.cs:38-43`、`146-162`）。
- **每帧 Tick 的顺序与预算**（`MainThreadDispatcher.cs:280-351`）：
  1. `UpdateCount++`、`LastTick = Time.frameCount`、首次采样 `Application.unityVersion`。
  2. 先把 `IncomingJobs` 全部转入 `ActiveJobs`（**先于**动作队列排空，以保证动作里新注册的 per-frame job 至少下一帧才 step，`286-288`）。
  3. 逆序遍历 `ActiveJobs`，每个 job 调一次 `RunStep()`；返回 false 则移除并归还 `JobSlots` 槽；单 job 异常被捕获、结束并归槽（`298-323`）。
  4. 从 `ConcurrentQueue` 最多出队 `maxPerFrame = 32` 个动作（`326`）；每个动作先查 `IsAlreadyDone`、再查 `DateTime.UtcNow > Deadline`（超时则 `OnTimeout()` 抛 `MAIN_THREAD_TIMEOUT`），然后 `try { Run() }`（`327-350`）。
- **两个不同性质的 deadline**：`DefaultTimeout = 30s` 是**排队 deadline**，只在动作被取出、真正运行**之前**检查；一旦开始执行就不可中断，主线程上没有任何看门狗（`MainThreadDispatcher.cs:30-35`、`337-341`；`docs/game-api-notes.md:338-347`）。HTTP 层另有 60s `CommandBackstop`，覆盖主线程与线程池两条分支（`HttpBridge.cs:72-77`、`615-645`）。
- **两类调度原语**：
  - `RunOnMainThreadAsync(Func<T>)`：一次性入队，返回 `Task<T>`，带超时与取消注册（`MainThreadDispatcher.cs:119-165`）。
  - `RunPerFrameOnMainThreadAsync(Func<bool> step, Func<T> onCompleted)`：注册一个“每帧 step 一次、返回 false 结束”的长任务，受 `ConcurrencyGate JobSlots` 限 32 并发，满则立刻 `DispatcherSaturatedException` → `503 BUSY` 而不是排队（`MainThreadDispatcher.cs:69-84`、`192-252`；`HttpBridge.cs:659-671`）。目前唯一使用者是 `invoke_power` 的 `pulses` 模式。

### 2.2 WorldBox 侧的时间与暂停控制（来自笔记与反射）

| 控制项 | 反射路径 | 语义与证据 |
|---|---|---|
| 用户暂停开关 | `Config.paused`（static bool property） | `pause`/`resume` 直接写入，返回 `previous_paused`（`Commands/Control/PauseCommand.cs:59-72`；`docs/game-api-notes.md:194`） |
| 有效暂停 | `MapBox.instance.isPaused()`；笔记称有效暂停 = `Config.paused \|\| ScrollWindow.isWindowActive() \|\| RewardedAds.isShowing()` | 任一窗口打开（含启动 `welcome`）即冻结模拟；`get_world_state.paused` 用游戏自己的有效值，`get_ui_state` 同时暴露 `config_paused`/`window_active`/`effective_paused`（`Reflection/GameUiAccess.cs:12-15`、`Reflection/WorldAccess.cs:146-162`、`Commands/Read/UiStateReport.cs:52-67`） |
| 启动窗抑制 | `Config.disable_startup_window`（static 字段） | 插件 `Awake` 时在首次载入世界前写入，避免无人值守时被 welcome 窗卡住（`Reflection/GameUiAccess.cs:115-157`、`Plugin.cs:66-71`） |
| 速度档位 | `Config.setWorldSpeed(string speed_id, bool updateDebug=true)`；当前档位读 `Config.time_scale_asset.id` | 资产来自 `AssetManager.time_scales`（`WorldTimeScaleLibrary`）；`set_speed` 用 `_catalog.Resolve("time_scales", id)` 预校验（`Commands/Control/SetSpeedCommand.cs:88-129`、`Reflection/GameSpeedAccess.cs:31-62`） |
| 世界生成/载入 | `MapBox.instance.setMapSize(int, int)` + `generateNewMap()`；`SaveManager.loadMapFromBytes(byte[])` | 都是异步跨帧（`SmoothLoader`），命令返回 `scheduled: true`，提示轮询 `get_world_state`（`Commands/Control/GenerateWorldCommand.cs:14-24`、`Commands/Control/LoadWorldCommand.cs:33-38`） |
| 载入中标志 | `Config.worldLoading`（= `SmoothLoader.isLoading()`） | 载入期间 `MapBox` 已报宽高，必须结合该标志判断世界就绪（`Reflection/WorldAccess.cs:123-144`；`docs/game-api-notes.md:318-321`） |
| 桥的“tick” | `MainThreadDispatcher.LastTick = Time.frameCount` | 见 `MainThreadDispatcher.cs:50-54`、`283`。它不是游戏模拟 tick，而是 Unity 渲染帧计数，出现在 `/health`、成功响应信封的 `tick` 与 `get_world_state.tick`（`GetWorldStateCommand.cs:81`、`HttpBridge.cs:765-769`）。`[推断]` 在 x5/x20 加速下模拟推进与 frameCount 非线性对应，用它判断“世界已生成完”只是弱信号 |

### 2.3 世界速度目录（WorldBox 0.51.2 实测表）

`docs/game-api-notes.md:248-267` 记录 `AssetManager.time_scales` 的 10 个 `WorldTimeScaleAsset`，字段含 `multiplier`/`ticks`/`conway_ticks`（`ListSpeedsCommand.cs:20-26` 还读取 `sonic`、`render_skip`）：

| id | multiplier | 备注 |
|---|---|---|
| `slow_mo` | 0.5× | 细粒度观察 |
| `x1` | 1× | 默认 |
| `x2`/`x3`/`x4` | 2/3/4× | UI 按钮 |
| `x5` | 5× | UI 按钮；原版 5+ 需付费解锁，但 API 层不强制 |
| `x10`/`x15`/`x20` | 10/15/20× | UI 隐藏，API 接受 |
| `x40` | **20×** | UI 隐藏；实际 multiplier 与 `x20` 相同，id 只是标签 |

`set_speed("x99")` 返回 `UNKNOWN_ASSET` 并列出全部合法 id（`SetSpeedCommand.cs:88-99`）；`list_speeds` 返回 `current`（`ListSpeedsCommand.cs:58-66`）。`Config.setWorldSpeed` 内部解析资产，桥只做字符串调用。字段 `ticks`/`conway_ticks` 暗示时间倍率不仅缩放帧间隔，也控制模拟 tick 数/康威生命类元胞更新频率，但笔记未给出公式。

### 2.4 多帧动作：脉冲与拖动

`invoke_power` 的 `pulses`（1–200，默认 1）把“按住鼠标每帧触发一次”合成化（`Commands/Action/InvokePowerCommand.cs:34-38`、`459-590`；`Commands/Action/PulsePath.cs:12-46`）：

- 每一 Unity 帧调用一次 delegate；`pulses/60` 秒完成（`InvokePowerCommand.cs:85-89` 描述；`PulsePath.cs:11-14` 注释 200 次≈3.3s@60fps）。
- `x2`/`y2` 给拖动终点，`PulsePath.At` 用 `t = index/(pulses-1)` 线性插值并 `Math.Round` 取整 tile；端点先做边界检查，因为舍入插值不会离开端点包围盒（`PulsePath.cs:35-45`、`InvokePowerCommand.cs:248-260`）。
- 软预算 `PulseRunBudget = 25s`，低于调度器 30s job deadline 与 Python 客户端 35s HTTP 超时；超预算或提前终止时返回**部分聚合**（`pulses_applied`、`accepted_count`、`stopped: turn_ended | world_changed | deadline | error`），而不是报错丢失已发生的世界变更（`InvokePowerCommand.cs:38`、`508-515`、`556-588`）。
- 世界变更守护：每步检查 `Config.worldLoading == true` 或 `MapBox.tiles_map` 数组引用不再等于开始时（`ReferenceEquals(GetTilesMap(), worldAtStart)`），因为生成/载入是**整体替换**数组而非原地修改，数组引用即世界身份（`InvokePowerCommand.cs:497-507`、`593-616`）。
- 取消：`RunPerFrameOnMainThreadAsync(..., cancellationToken)` 把桥关闭令牌接入，TCS 取消并释放注册（`MainThreadDispatcher.cs:254-278`）。

### 2.5 事件队列与异步模式

- 没有通用事件总线给游戏事件；`MessageBus` 是代理间内存消息队列（`Session/MessageBus.cs:20-161`）。
- 没有协程/状态机；多阶段行为只有 `PerFrameJob`。
- 后台/离屏模拟：无；所有游戏调用都在 Unity 主线程。`load_world` 的文件读取与路径解析在 HTTP 线程池执行，只把 `loadMapFromBytes` 编组到主线程（`LoadWorldCommand.cs:40-56`、`196-211`）。

### 2.6 对自研模拟循环与时间调度的对照启示

本仓库虽无模拟循环，却把“外部如何安全地驱动一个单线程 Unity 模拟”这个问题解得很透，可直接映射为自研的三条规则：第一，**模拟/游戏状态只允许在帧循环内改**——所有命令无论来自 AI、调试控制台还是回放脚本，都先入 `ConcurrentQueue`，由注入 `PlayerLoop` 的 `Tick` 在每帧固定预算（32 个动作、32 个跨帧 job）内消费；自研若给游戏做脚本/AI 接口，应照搬“队列 + 帧预算”，而不是在任意线程直接调游戏函数。第二，**跨帧动作要有显式生命周期**：`invoke_power(pulses)` 证明“按住鼠标”这类持续操作应建模为 per-frame job，每帧只做一步、可被回合结束/世界替换/预算耗尽/异常四类条件优雅终止，并返回已完成计数；自研的“持续施法/拖动刷地形/时间轴演出”可以套用同一状态机。第三，**时间速度与暂停是资产/配置而非硬编码**：`WorldTimeScaleAsset` 只有 `id + multiplier + ticks/conway_ticks`，`set_speed` 只解析资产 id 并调 `Config.setWorldSpeed(string, bool)`；暂停拆成 `Config.paused` 与“窗口打开/载入中”两类阻塞源，对外分别报告。自研应把时间控制集中到一个 `TimeControl` 模块，使“模拟 tick 频率（固定步长）”“渲染倍速”“有效暂停条件”彼此独立，便于将来做回放、确定性测试与无头加速模拟。此外，`LastTick=Time.frameCount` 的实现提醒：**对外报告的“tick”要明确是渲染帧还是模拟步**，两者在变速下会分叉；自研对外 API 最好同时暴露 `frame` 与 `sim_tick`/`sim_step`。

## 3. 世界生成与环境模拟

### 3.1 生成管线（黑盒入口）

- `generate_world(zone_x?, zone_y?)`：若两者均给，调用 `MapBox.instance.setMapSize(zone_x, zone_y)`，再 `generateNewMap()`；每个 zone = 64 tiles，参数范围 2–16，默认 4×4 → **256×256**，最大 16×16 → **1024×1024**（`Commands/Control/GenerateWorldCommand.cs:14-24`、`55-71`、`96-137`；`docs/command-reference.md:76`）。
- 生成/载入异步跨多帧，命令响应只表示“已调度”（`GenerateWorldCommand.cs:139-147`、`LoadWorldCommand.cs:213-220`）。生成后地图为空（无王国/城市/演员，`GenerateWorldCommand.cs:15`）。
- 噪声、板块、侵蚀、水文、气候、生物群系、资源分布算法：**笔记完全未记录**，仅列出 `AssetManager.biome_library`（`BiomeLibrary`）与 `terraform`（`TerraformLibrary`）存在（`docs/game-api-notes.md:58-59`）。`TODOS.md:242` 把 `terraform(action_id, x, y, radius)` 列为未承诺想法。因此不能声称本仓库揭示了生成算法。

### 3.2 网格与地形/覆盖层模型

可确认的 WorldBox 地形数据模型（对自研网格有直接价值）：

- **网格容器**：`MapBox.width`/`MapBox.height` 为 static int；`internal WorldTile[,] tiles_map` 二维矩形数组，`internal WorldTile[] tiles_list` 平坦列表（`docs/game-api-notes.md:18-29`）。桥以 `(x, y)` 调用 `Array.GetValue(x, y)` 取 tile，边界用数组 `GetLength(0/1)` 校验（`Reflection/WorldAccess.cs:168-189`），意味着 x 是第一维、行/列布局为 `[x, y]`。
- **双层地形**：`WorldTile` 有 `main_type`（地面）与 `top_type`（覆盖装饰），另含 `Height`、`x`、`y`、`_units`（站在该格的演员集合）（`Commands/Read/GetTileCommand.cs:70-79`、`QueryActorsCommand.cs:187-194`）。写入用 `WorldTile.setTileType(string id)`（字符串重载内部做资产查找；存在重载陷阱见 §12）与 `WorldTile.setTopTileType(TopTileType asset, bool updateStats=true)`（`Commands/Action/PaintTileCommand.cs:17-20`、`218-253`；`docs/game-api-notes.md:191`）。注释说明游戏内部自行处理脏标记、邻接墙重算、统计更新（`PaintTileCommand.cs:19`）`[自述]`。
- **TileType 资产**：`TileLibrary : TileLibraryMain<TileType>`，`TileType : TileTypeBase : Asset`，`TileTypeBase` 字段含 `unit_death_action`（`WorldAction`）、`step_action`（`TileStepAction`）、`step_action_chance`（float）、`force_edge_variation` 以及生物群落标签/颜色/高度带等（笔记概括为 “biome tags, colors, height bands, etc.”）（`docs/game-api-notes.md:121-145`）。`TileLibrary` 静态字段给出地形分层直觉：`summit, mountains, hills`（高度带）；`deep_ocean, close_ocean, shallow_waters`（水深带）；`sand, soil_low, soil_high`（土质）；`lava0..lava3` 与 `lava_types`（熔岩渐变）；`pit_deep_ocean, pit_close_ocean, pit_shallow_waters`（深渊坑）；`grey_goo`；`array_tiles` 为固定 256 槽查找表（`docs/game-api-notes.md:124-132`）。
- **发现工具读取的地形字段**：`list_tiles` 附加 `color_hex`、`edge_color_hex`、`has_biome_tags`、`force_edge_variation`（`Commands/Discovery/ListTilesCommand.cs:15-21`），股票版本约 20 个 tile id（`README.md:162`；`docs/command-reference.md:37`）。
- **TopTile 库**：`AssetManager.top_tiles`（`TopTileLibrary`），用于森林、道路、荒地等覆盖（`docs/game-api-notes.md:52`；`paint_tile` 的 `top_id`）。
- **逐格行为线索**：`TileTypeBase.step_action` + `step_action_chance` 暗示某些地形按概率执行 tile 步进动作（如草蔓延、熔岩流动）`[推断]`；`unit_death_action` 暗示致死地形（熔岩/深水）的死亡处理 `[推断]`。具体 `TileStepAction`/`WorldAction` 内容未记录。

### 3.3 环境模拟规则

- 没有元素/元胞/流体/热/气压/化学的反编译细节。可观察线索只有：`WorldTimeScaleAsset.conway_ticks`（`docs/game-api-notes.md:251`）暗示存在类似康威元胞机的周期性更新；`lava0..lava3` 四级状态暗示熔岩扩散/冷却；`grey_goo` 暗示可扩散的“灰蛊”物质；`step_action_chance` 暗示 per-tile 概率步进。以上均为基于命名与字段的 `[推断]`，笔记未给规则。
- 世界级配置：`MapBox.map_stats`（`MapStats`）、`MapBox.world_laws`（`WorldLaws`）、`MapBox.era_manager.getCurrentAge()` 返回 `WorldAgeAsset`（`docs/game-api-notes.md:23-36`），以及 `AssetManager.biome_library`/`terraform`。这些说明游戏有“世界法则”“时代”“生物群系”系统，但桥只读取了 `map_stats` 的三个计数器（`GetWorldStateCommand.cs:55-73`），其余字段未暴露。
- `paint_tile` 半径是一个**欧氏圆盘**逐格调用 `setTileType`/`setTopTileType`，越界与 null 格静默跳过并计数 `skipped`（`PaintTileCommand.cs:153-215`），复杂度 O(r²)。最大 radius 200（`PaintTileCommand.cs:78-86`），在 1024² 地图上约 12.6 万格单帧主线程调用 `[推断]`，是潜在卡顿点（命令未设预算）。

### 3.4 对自研网格与环境模拟的迁移意义

虽然拿不到生成算法，但桥暴露的**数据结构约束**本身就能指导自研设计：其一，`zone × 64` 的地图尺寸单位说明游戏内部以 64 格方块作为生成/加载的粗粒度分块 `[推断]`，自研可沿用“逻辑区（zone）→ 64×64 块 → tile”三级，既便于异步分块生成，也便于按块做脏区域重算与多线程任务切分。其二，`TileTypeBase` 上的 `step_action` + `step_action_chance` 是典型的“把环境规则数据挂在瓦片资产上、由模拟循环按概率触发”的轻量元胞自动机模式：每个 tile 类型自带行为而不是在模拟代码里写 if-else 分支链，自研若照此做，新增 Mod 瓦片即可自带蔓延/燃烧/腐蚀规则。其三，`force_edge_variation` 与 `color_hex`/`edge_color_hex` 表明瓦片资产同时携带视觉信息（边缘变体），符合“数据驱动资产同时服务模拟与渲染”的思路，但桥注释说明 `setTileType` 会内部重算邻接墙并更新统计，自研必须保留这种**单一写入口 + 缓存失效**纪律，避免调用方直接改 `main_type` 造成邻接数据不一致。其四，`lava0..lava3` 这类多级同族 id 与 `TileLibrary` 把同类瓦片归为静态字段/列表（`lava_types`），提示“状态渐变型地形”可用一组有序资产表达；若自研需要流体/高度层，仍应另建数值场（`Height` 已是独立字段，说明高度不是靠 tile 类型枚举——高度与地面类型正交）。以上均需 `[推断]` 看待，因笔记未给出这些字段的运行时行为。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：活体管理器 vs 资产模板

WorldBox 有**两套注册表，桥的文档反复强调不要混淆**（`docs/game-api-notes.md:351-361`）：

| 资产库（模板） | 活体管理器（实例） |
|---|---|
| `AssetManager.actor_library`（`ActorAssetLibrary : BaseLibraryWithUnlockables<ActorAsset>`） | `MapBox.instance.units`（`ActorManager : SimSystemManager<Actor, ActorData>`） |
| `AssetManager.kingdoms`（`KingdomLibrary`，实为种族定义 `docs/game-api-notes.md:57`） | `MapBox.instance.kingdoms`（`KingdomManager : MetaSystemManager<Kingdom, KingdomData>`） |
| `AssetManager.tiles` | `MapBox.instance.tiles_map[x,y]`、`tiles_list` |
| — | `MapBox.instance.cities`（`CityManager : MetaSystemManager<City, CityData>`） |

活体管理器继承关系（`docs/game-api-notes.md:151-183`）：

```csharp
public abstract class CoreSystemManager<TObject, TData>
    : SystemManager<TObject, TData>, IEnumerable<TObject>, IEnumerable
    where TObject : CoreSystemObject<TData>, new()
    where TData   : BaseSystemData, new()
{
    public IEnumerator<TObject> GetEnumerator() => _hashset.GetEnumerator();
    public override int Count => _hashset.Count;
}
```

要点：`SimSystemManager`（演员）与 `MetaSystemManager`（王国/城市）都继承 `CoreSystemManager`，底层存储是私有 `HashSet<TObject>`；只有 `SimSystemManager` 有 `getSimpleList()`，`MetaSystemManager` 没有。桥早期反射 `getSimpleList()` 导致 `list_kingdoms` 恒返回 0，修复方式是统一把管理器转为 `IEnumerable` 遍历、用 `Count` 属性取数量（`docs/game-api-notes.md:291-295`；`Reflection/WorldAccess.cs:216-257`；`docs/compatibility.md:14` 记录 0.1.0 缺陷）。

### 4.2 Actor（演员）字段与生成

- 桥实际反射到的 `Actor` 成员：`asset`（→ `.id` 作为种族 id）、`kingdom`（→ `.id`）、`current_tile`（→ `.x`、`.y`）、`isAlive()`、`getName()`（`Commands/Read/QueryActorsCommand.cs:156-232`；`GetTileCommand.cs:77-96`；`ListKingdomsCommand.cs:95-117`）。`ActorAsset` 成员：`id`、`race`、`subspecies`、`asset_type`、`base_health`、`base_damage`、`base_speed`、`water_walking`、`kingdom_id_wild`（`Commands/Discovery/ListActorsCommand.cs:15-24`；`docs/game-api-notes.md:192`；`SpawnCommand.cs:20-22`）。
- 生成入口：`ActorManager.spawnNewUnit(string id, WorldTile tile, bool spawnSound=false, bool miracle=false, float spawnHeight=6f, Subspecies sub=null, bool giveOwnerlessItems=false, bool adult=false)` 返回新 `Actor`，未知 id 返回 null，自动通过 `ActorAsset.kingdom_id_wild` 分配野生王国（`docs/game-api-notes.md:192`；`SpawnCommand.cs:182-217`）。桥按参数个数 ≥7 且首参 string 匹配重载（`SpawnCommand.cs:242-269`），传 `spawnSound=true`、`miracle=false`、`spawnHeight`（默认 6）、`sub=null`、`giveOwnerless=false`、`adult`。`count` 1–100；全部失败抛 `GAME_REJECTED` 并提示地形不耐受（如陆生动物落水，`SpawnCommand.cs:219-226`）。
- 数量级：股票 0.51.x 约 **322 个 ActorAsset**、**339 个 GodPower**、**20 个 tile**、**10 个 speed**（`README.md:162`；`docs/command-reference.md:37-40`；`docs/index.md:30`）。
- 空间索引：演员本身无独立空间索引；世界用 `WorldTile[,]` O(1) 定位，演员通过 `current_tile` 指回所在格，tile 通过 `_units` 聚合格内演员（`GetTileCommand.cs:75-96`）。`query_actors` 是 `units` 全量线性扫描 + 过滤 + offset/limit 分页（`QueryActorsCommand.cs:144-246`），默认 limit 500、最大 5000，返回 `matched/returned/total_scanned/has_more`。

### 4.3 AI、需求、任务与寻路

- **本仓库不包含 WorldBox 的 AI 源码**，笔记也未记录需求/目标/行为树/GOAP/寻路。只能列出间接线索：`ActorData : BaseSystemData`、`CoreSystemObject<TData>`（存储与数据分离）、`WorldTile._units`、`isAlive()`、`current_tile`、`Client` 命令描述中“绝大多数的 spawn/灾难都由 GodPower 统一”的叙述。`[推断]` WorldBox 采用“元数据对象 + 每格 actor 列表”的经典沙盒结构，模拟按帧由游戏内部系统驱赶，但 AI 决策层级、工作队列、寻路算法均无法从本仓库获知。
- 多智能体层是**外部 AI 玩家的调度系统**，不是游戏内 NPC AI，其设计（角色、权限、回合、消息）在 §7、§10 讨论，可迁移到“AI 导演/玩家混合”场景。

### 4.4 对自研实体与 AI 调度的迁移意义

从“可观测接口”的角度，WorldBox 的演员模型给了几条可借鉴的工程约束：`Actor` 用 `asset` 指向模板、用 `isAlive()` 标志而非立即从集合移除（桥遍历时逐个调 `isAlive()` 过滤，`QueryActorsCommand.cs:156-166`），这是沙盒游戏处理“尸体重/死亡记录/延迟回收”的常见做法 `[推断]`；`current_tile` + `tile._units` 形成双向邻接，令“查格子上的演员”成为 O(格内数量) 而不是全量扫描，适合碰撞/战斗/拾取，但 `query_actors` 仍需要全表线性扫描做全局筛选，说明游戏未维护种族/王国级二级索引 `[推断]`——自研若实体规模上万，应补上按种族/王国的计数或分区索引，否则管理端查询和 AI 观察会变成 O(N)。`ActorManager : SimSystemManager<Actor, ActorData>` 与 `KingdomManager : MetaSystemManager<Kingdom, KingdomData>` 的命名区分（Sim = 逐 tick 模拟对象，Meta = 低频/宏观对象）提示了两级模拟频率的架构意图 `[推断]`：演员高频、王国城市宏观低频；桥侧 `get_world_state` 把两类 `Count` 混在一个快照里，自研可显式把“模拟对象更新频率/LOD”做成管理器属性。最后，`spawnNewUnit` 需要 `WorldTile` 引用而非坐标、且带 `Subspecies`、`spawnHeight`、`adult`、`miracle` 等参数，说明生成逻辑负责初始状态（物种亚种、掉落动画高度、幼体/成体、神迹标记），自研生成 API 应保留“位置 + 模板 + 初始状态包”的参数形状，便于调试与 AI 批量调用。

## 5. 宏观系统

### 5.1 王国（Kingdom）与城市（City）

- 活体：`MapBox.instance.kingdoms`（`KingdomManager : MetaSystemManager<Kingdom, KingdomData>`）与 `cities`（`CityManager : MetaSystemManager<City, CityData>`）（`docs/game-api-notes.md:158-161`）。
- 桥读到的 `Kingdom` 字段：`id`、`name`、`asset`（→ `.id` 作为 race id）、`king`（→ `getName()`）、`capital`（→ `.id`）、`cities`（`ICollection` → `.Count`）、`units`（`ICollection` → `.Count`）、`wild`（bool）、`isAlive()`（`Commands/Read/ListKingdomsCommand.cs:70-117`）。`include_wild=false` 默认过滤野生王国（动物群、海怪）（`ListKingdomsCommand.cs:59-88`）。
- `City` 字段：`id`、`name`、`kingdom`（→ `.id`/`.name`）、`leader`（→ `getName()`）、`buildings`（`ICollection` → `.Count`）、`units`（`ICollection` → `.Count`）、`isRekt()`（毁灭标记，`ListCitiesCommand.cs:70-111`）。
- 终身统计 `MapStats`：`population`（long）、`kingdomsCreated`（long）、`citiesCreated`（long）（`GetWorldStateCommand.cs:55-73`）。`get_world_state` 汇总：`width/height/seed/tick/paused/population_alive/population_lifetime/kingdoms_alive/kingdoms_ever_created/cities_alive/cities_ever_created`（`GetWorldStateCommand.cs:75-90`）；其中 alive 数是管理器 `Count`，终身数来自 `map_stats`。
- 宏观-微观耦合点：`kingdom.units`/`kingdom.cities` 是集合视图；`city.units`/`city.buildings`；`actor.kingdom` 与 `actor.asset.id`；`kingdom.asset.id` 作为 race。`objective_status` 给出每王国 `{id, name, units, cities, wild}` 作为比分板原始数据，明确不在服务端计算得分（`Commands/Meta/ObjectiveStatusCommand.cs:70-115`；`docs/multi-agent.md:207-221`）。

### 5.2 文化、宗教、村庄、经济、战斗、健康、生态

- 笔记中**没有**出现 Culture、Religion、Village、Clan、Trade、Economy、Diplomacy、War 对象的字段记录。`ListPowersCommand` 读取的 power 资产字段 `show_in_kingdoms_panel`、`show_in_clans_panel`（`Commands/Discovery/ListPowersCommand.cs:22-29`）证明游戏存在“氏族（clan）”面板概念，但桥未反射其对象。`AssetManager` 约 150 个静态字段中，笔记只列出 14 个实际用到的（`docs/game-api-notes.md:45-66`），并提到 `buildings`、`items`、`projectiles`、`effects_library`、`spells`、`disasters`、`terraform`、`biome_library` 为“future/informational”。
- `[推断]` 文化/宗教在 WorldBox 中应是独立资产库与王国/城市上的引用；`WorldLaws`、`WorldAgeAsset` 属于世界级宏观状态。但**没有代码证据**表明桥能读取它们，本文不编造字段名。
- 战斗/健康仅能从 `ActorAsset.base_health/base_damage/base_speed` 与 `isAlive()` 推断存在数值属性；生态仅能从 `wild` 王国、`spawnNewUnit` 地形限制、`TileTypeBase.unit_death_action` 间接观察。宏观更新频率与抽象层级（是否 LOD/聚合）无任何记录。

### 5.3 对自研宏观系统与历史演化的迁移意义

WorldBox 的宏观数据在桥里只露出“骨架”：国家→城市→单位三层引用、`wild` 标记、`isAlive`/`isRekt` 两种生命周期标志、以及 `MapStats` 的终身计数器。对自研宏观历史演化有三点启发：第一，**同时维护实时计数与终身累计**（`population_alive` vs `population_lifetime`、`kingdoms_alive` vs `kingdoms_ever_created`），才能在不保存完整编年史的前提下支持“本世纪诞生了几个王国”这类叙事统计，代价仅是几个 long 字段（`GetWorldStateCommand.cs:55-89`）。第二，**把“文明”与“野生群落”放进同一管理器并用布尔位区分**（`kingdom.wild`），使动物群、海怪也拥有王国归属与单位列表，`spawn` 时自动落到 `kingdom_id_wild`；自研若让动物/怪物与文明共用“势力”容器，可以统一仇恨、领土、AI 目标接口，但查询时需如 `list_kingdoms` 那样提供默认过滤以及 `include_wild` 开关（`ListKingdomsCommand.cs:59-88`）。第三，**宏观数据只读快照、评分逻辑放客户端**：`objective_status` 只给 `{units, cities, wild}` 指标而不算分，避免游戏机制改动导致服务端评估器失灵（`ObjectiveStatusCommand.cs:12-16`、`docs/multi-agent.md:219-221`）。对自研“历史推进/AI 导演”而言，可借鉴“宏观指标只暴露原子事实，叙事/胜负判断由上层策略决定”的分层，使同一份世界可服务竞争、合作、观察多种玩法。文化/宗教等更深层规则在本仓库不可见，若自研需要，建议在资产层预埋 `CultureAsset/ReligionAsset` 与王国引用，并用类似 `list_*` 的发现接口尽早暴露，方便调试与 Mod 化。

## 6. 关键数据模型与数据结构

### 6.1 WorldBox 侧核心类型速查

| 类型 | 关键成员 | 语义/来源锚点 |
|---|---|---|
| `MapBox : MonoBehaviour` | `static instance`、`static width/height`、`static current_world_seed_id`、`WorldTile[,] tiles_map`、`WorldTile[] tiles_list`、`MapStats map_stats`、`WorldLaws world_laws`、`ActorManager units`、`KingdomManager kingdoms`、`CityManager cities`、`era_manager`、`isPaused()`、`setMapSize(int,int)`、`generateNewMap()`、`loopWithBrush(...)` | `docs/game-api-notes.md:18-36`、`151-161`；`WorldAccess.cs:48-162`；`GenerateWorldCommand.cs:96-137`；`docs/game-api-notes.md:211-212` |
| `World`（静态别名） | `world => MapBox.instance`、`world_era => MapBox.instance.era_manager.getCurrentAge()` | `docs/game-api-notes.md:31-36` |
| `AssetManager`（static） | `tiles`、`top_tiles`、`actor_library`、`powers`、`spells`、`disasters`、`kingdoms`、`biome_library`、`terraform`、`buildings`、`projectiles`、`items`、`effects_library`、`time_scales` 等约 150 个静态库字段 | `docs/game-api-notes.md:43-66` |
| `AssetLibrary<T> : BaseAssetLibrary` | `List<T> list`、`[NonSerialized] Dictionary<string,T> dict`、`get(string id)`（未命中 null）、`has(string)`、`total_items => list.Count` | `docs/game-api-notes.md:70-83`；`AssetCatalog.cs:258-298` |
| `Asset : IEquatable<Asset>` | `[JsonProperty(Order=-1)] public string id`；模板/内部资产以 `$` 或 `_` 为前缀，用 `isTemplateAsset()` 过滤 | `docs/game-api-notes.md:100-111`；`AssetCatalog.cs:66-72` |
| `CoreSystemManager<TObject,TData>` | `HashSet<TObject>` 存储，实现 `IEnumerable<TObject>` 与 `Count` | `docs/game-api-notes.md:163-180`；`WorldAccess.cs:228-257` |
| `WorldTile` | `main_type`、`top_type`、`Height`、`x`、`y`、私有 `_units` 列表；`setTileType(string)`、`setTopTileType(TopTileType, bool)` | `GetTileCommand.cs:70-79`；`QueryActorsCommand.cs:187-194`；`PaintTileCommand.cs:177-200`；`docs/game-api-notes.md:191` |
| `TileTypeBase : Asset` | `unit_death_action`、`step_action`、`step_action_chance`、`force_edge_variation`、颜色/生物群落/高度带 | `docs/game-api-notes.md:137-144` |
| `Actor` / `ActorAsset` | 见 §4.2；`getName()`、`isAlive()` 为方法；`Asset` 字段为模板引用 | `QueryActorsCommand.cs:156-232`；`ListActorsCommand.cs:15-24` |
| `Kingdom` / `City` | 见 §5.1 | `ListKingdomsCommand.cs:95-117`；`ListCitiesCommand.cs:93-111` |
| `GodPower`（资产库 `powers`） | 5 个委托字段：`click_action`、`click_power_action`、`click_brush_action`、`click_power_brush_action`、`toggle_action`；另有 `click_special_action`（未驱动）；资产附加字段 `tab_id`、`target_type`、`tooltip_text_locale_id`、`show_in_kingdoms_panel`、`show_in_clans_panel` | `PowerDelegateFields.cs:72-87`；`ListPowersCommand.cs:22-29`；`docs/game-api-notes.md:193`、`308-316` |
| `Config`（static） | `paused`、`worldLoading`、`current_brush`、`current_brush_data`、`time_scale_asset`、`disable_startup_window`、`setWorldSpeed(string,bool)` | `WorldAccess.cs:123-144`；`GameUiAccess.cs:100-157`；`BrushAccess.cs:41-55`；`GameSpeedAccess.cs:31-40`；`SetSpeedCommand.cs:101-121` |
| `Brush` / `BrushData` | `Brush.get(int pSize, string pID="circ_")`、`Brush.get(id)`、`BrushData.pos`（预计算偏移数组）、`AssetManager.brush_library` | `docs/game-api-notes.md:216-222`；`BrushAccess.cs:78-109` |
| `ScrollWindow`（static） | `isWindowActive()`、`getCurrentWindow()`、实例 `screen_id`、`hideAllEvent(bool pWithAnimation)` | `GameUiAccess.cs:42-98` |
| `SaveManager`（static） | `saveWorldToDirectory(string folder, bool compress=true, bool checkFolder=true)`、`loadMapFromBytes(byte[] zippedBytes)` | `docs/game-api-notes.md:197-198`；`SaveWorldCommand.cs:116-135`；`LoadWorldCommand.cs:176-211` |
| `PlayerControl` / `HotkeyLibrary` | `clickPower`、`first_pressed_type`、`click_interval`、`HotkeyLibrary.many_mod` | `docs/game-api-notes.md:193`、`234-244` |
| `SmoothLoader` | 异步生成/载入；`Config.worldLoading = SmoothLoader.isLoading()` | `docs/game-api-notes.md:196`；`WorldAccess.cs:123-127` |

### 6.2 内存布局判断

- `tiles_map` 是矩形二维引用数组 `WorldTile[,]`，即 **按对象引用的 AoS 网格**，不是 SoA/ECS 扁平数组 `[struct]`；`tiles_list` 提供平坦遍历视图（`docs/game-api-notes.md:24-25`）。每格一个 `WorldTile` 对象携带 `main_type/top_type/Height/_units`，并持有 tile 资产引用。
- 活体演员存于 `HashSet<Actor>`（`CoreSystemManager`），无稳定索引池；桥通过枚举快照成 `List<object>` 再筛选（`WorldAccess.cs:228-247`）。
- 资产库是 `List<T>` + `Dictionary<string,T>` 双结构（顺序遍历 + id O(1) 查找），`Asset` 用引用相等/`IEquatable<Asset>`。`[推断]` 游戏用 `array_tiles`（固定 256 槽）做快速 tile 查找，类似数字 id → 资产表；`Dictionary<string,T>` 的字符串键查找可能只在加载/查找时使用。
- 反射层自身数据结构：`ConcurrentDictionary<string, Type?/MethodInfo?/FieldInfo?/PropertyInfo?>`（`GameRefs.cs:27-30`）；`WorldAccess` 用自定义 `TypeMemberKey` 结构缓存字段/属性/方法，方法键含参数个数（`WorldAccess.cs:38-40`、`309-370`、`400-417`）；`AssetCatalog.LibraryView` 每个 AssetManager 字段名一个实例，缓存 `list`/`dict`/`get`/按 item 类型的 `id` 与任意字段（`AssetCatalog.cs:217-332`）。

### 6.3 精炼代码片段：统一资产遍历（反射桥的核心抽象）

```csharp
// docs/game-api-notes.md:87-98 的伪代码，实际落地见 AssetCatalog.cs:258-316
var amType   = Type.GetType("AssetManager, Assembly-CSharp");
var libField = amType.GetField("tiles" /* 或 "actor_library","powers" */);
var library  = libField.GetValue(null);                 // static 字段
var list     = library.GetType().GetField("list").GetValue(library) as IEnumerable;
foreach (var item in list) {
    var id = (string)item.GetType().GetField("id").GetValue(item);
    if (id[0] == '$' || id[0] == '_') continue;         // 过滤模板/内部资产
    // ...
}
```

`AssetCatalog.ListAssets(libraryFieldName, extraFields)` 对每个资产只提取 JSON 可序列化的基础类型（`string/bool/int/long/float/double/Enum`，`AssetCatalog.cs:194-210`），按 `item.GetType()` 缓存字段偏移；`Resolve` 优先调用库的 `get(string)` 方法，失败才回退走 `dict`（`AssetCatalog.cs:274-298`）。这一层之所以关键，是因为“**一段反射代码即可列举/解析游戏里任意资产 id**”（`AssetCatalog.cs:10-22`）。

### 6.4 精炼代码片段：管理器遍历（两种管理器统一）

```csharp
// Reflection/WorldAccess.cs:228-247
public IList? GetSimpleList(object manager)
{
    if (manager is IEnumerable enumerable)          // 非泛型 IEnumerable，兼容 Sim/Meta 两支
    {
        var list = new List<object>();
        foreach (var item in enumerable) if (item != null) list.Add(item);
        return list;
    }
    _log.LogWarning($"[WorldAccess] {manager.GetType().FullName} does not implement IEnumerable...");
    return null;
}
```

### 6.5 核心数据结构字段表（字段 / 类型 / 内存布局 / 容器选型）

**表 A：WorldBox 侧对象（类型列来自反编译笔记与反射代码，“?”表示代码只按目标类型读取、未确认 CLR 精确声明）**

| 所属 | 字段 / 成员 | 类型（依据） | 布局 / 容器 | 语义与桥的使用 |
|---|---|---|---|---|
| `MapBox` | `instance` | `MapBox` static | 单例静态引用 | 唯一世界入口，`WorldAccess.MapBoxInstance` 反射 `GetField("instance", Static|NonPublic|Public)`（`WorldAccess.cs:50-65`） |
| `MapBox` | `width`, `height` | `int` static | 静态值 | 地图瓦片尺寸；`zone × 64`（`WorldAccess.cs:67-99`；`GenerateWorldCommand.cs:23`） |
| `MapBox` | `current_world_seed_id` | `int` static | 静态值 | 世界种子，只读暴露（`WorldAccess.cs:101-116`；`GetWorldStateCommand.cs:45`） |
| `MapBox` | `tiles_map` | `WorldTile[,]` internal instance | 矩形二维引用数组，`[x,y]`；`GetLength(0/1)` 作为宽高 | O(1) 坐标寻址；数组引用即“世界身份”（`WorldAccess.cs:175-188`；`InvokePowerCommand.cs:593-616`） |
| `MapBox` | `tiles_list` | `WorldTile[]` internal instance | 平坦引用数组 | 顺序遍历视图（笔记记录，桥未用，`docs/game-api-notes.md:25`） |
| `MapBox` | `units` / `kingdoms` / `cities` | `ActorManager` / `KingdomManager` / `CityManager` 实例引用 | 各自 `HashSet<T>` 存实体，实现 `IEnumerable<T>`+`Count` | 万级实体无序集合；桥统一转 `IEnumerable` 枚举（`docs/game-api-notes.md:151-180`；`WorldAccess.cs:118-121`） |
| `MapBox` | `map_stats` | `MapStats` 引用 | 值对象，字段 `population`/`kingdomsCreated`/`citiesCreated` 读为 `long` | 终身计数器（`GetWorldStateCommand.cs:55-73`） |
| `MapBox` | `world_laws` | `WorldLaws` 引用 | 对象引用 | 世界法则；笔记只给字段名（`docs/game-api-notes.md:27`） |
| `MapBox` | `era_manager` | 管理器引用（笔记经 `World.world_era` 访问 `era_manager.getCurrentAge()`） | 对象 | 当前 `WorldAgeAsset`（`docs/game-api-notes.md:35`） |
| `WorldTile` | `main_type` | 资产引用（TileType/TileTypeBase） | 对象引用；`.id` 为 string | 地面类型（水/沙/土/熔岩等）；`get_tile` 读 `main_type.id`（`GetTileCommand.cs:70`、`112-113`） |
| `WorldTile` | `top_type` | 资产引用（TopTileType） | 对象引用；`.id` string | 覆盖装饰（森林/道路/荒地）；写用 `setTopTileType(TopTileType,bool)`（`GetTileCommand.cs:71`；`PaintTileCommand.cs:189-200`） |
| `WorldTile` | `Height` | 整数（代码 `Read(tile,"Height") as int?`） | 值字段/属性 | 与地面类型正交的高度（`GetTileCommand.cs:72`；`WorldAccess.cs:372-386`） |
| `WorldTile` | `x`, `y` | 整数（代码 `as int?`） | 值字段 | tile 坐标；演员→tile→坐标用于矩形筛选（`QueryActorsCommand.cs:187-194`） |
| `WorldTile` | `_units` | 集合（代码按 `IEnumerable` 遍历） | 私有集合，`[推断]` 为 `List<Actor>` 或类似 | 格内演员表；`get_tile` 直接枚举避免建委托（`GetTileCommand.cs:75-96`） |
| `Actor` | `asset` | `ActorAsset` 引用 | 对象引用 → `.id` string | 种族/生物模板；`race` 过滤与返回 `asset_id`（`QueryActorsCommand.cs:168-173`） |
| `Actor` | `kingdom` | `Kingdom` 引用 | 对象引用 → `.id` long? | 所属势力；野生由 `ActorAsset.kingdom_id_wild` 指定（`QueryActorsCommand.cs:175-185`；`SpawnCommand.cs:20-22`） |
| `Actor` | `current_tile` | `WorldTile` 引用 | 对象引用 → `.x/.y` | 所在格；空间筛选依据（`QueryActorsCommand.cs:187-194`） |
| `Actor` | `isAlive()` / `getName()` | 方法 → `bool` / `string` | 反射调用（无参数重载优先） | 存活过滤与显示名（`QueryActorsCommand.cs:156-166`；`WorldAccess.cs:356-363`） |
| `Kingdom` | `id`/`name`/`wild` | `long?` / `string` / `bool` | 字段 | 标识、名称、野生标记（`ListKingdomsCommand.cs:84`、`104-115`） |
| `Kingdom` | `asset` | 资产引用 → `.id` | 对象 | 实为种族定义（返回为 `race`）（`ListKingdomsCommand.cs:97`、`106`；`docs/game-api-notes.md:57`） |
| `Kingdom` | `king`/`capital` | `Actor`/`City` 引用 | 对象 | 国王（`getName()`）、首都（`id`）（`ListKingdomsCommand.cs:98-112`） |
| `Kingdom` | `cities`/`units` | `ICollection` | 集合引用，读 `.Count` | 宏观计数（`ListKingdomsCommand.cs:100-114`） |
| `City` | `kingdom`/`leader`/`buildings`/`units` | `Kingdom`/`Actor`/`ICollection`/`ICollection` | 引用/集合 | `building_count`/`unit_count`；`isRekt()` 过滤已毁城市（`ListCitiesCommand.cs:70-111`） |
| `MapStats` | `population`/`kingdomsCreated`/`citiesCreated` | `long` | 值字段 | 终身累计（`GetWorldStateCommand.cs:61-72`） |
| `Config` | `paused`/`worldLoading`/`current_brush` | static `bool`/`bool`/`string` 属性（`current_brush` 可写，setter 联动 `current_brush_data`） | 静态属性 | 暂停开关、载入中、笔刷选择（`PauseCommand.cs:59-72`；`WorldAccess.cs:128-144`；`BrushAccess.cs:170-194`） |
| `Config` | `time_scale_asset` | 静态引用 → `.id` string、`.multiplier` float | 静态字段 | 当前速度资产（`GameSpeedAccess.cs:31-61`；`SetSpeedCommand.cs:126`） |
| `Config` | `disable_startup_window` | static `bool` 字段 | 静态字段 | 启动欢迎窗抑制（`GameUiAccess.cs:120-157`） |
| `GodPower` | 5 个点击/开关委托 + `click_special_action` | `Delegate`（`PowerActionWithID`/`PowerAction`/`PowerToggleAction` 等） | 实例字段（`PowerDelegateFields` 按具体 power 类型缓存 `FieldInfo`） | `invoke_power` 驱动面；`click_special_action` 未驱动（`PowerDelegateFields.cs:72-87`；`docs/game-api-notes.md:193`、`308-316`） |
| `WorldTimeScaleAsset` | `id`/`multiplier`/`ticks`/`conway_ticks`/`sonic`/`render_skip` | `string`/`float`/若干（`ListSpeedsCommand` 只序列化基础类型） | 资产字段 | 速度档与模拟节拍线索（`ListSpeedsCommand.cs:20-26`；`docs/game-api-notes.md:251`） |
| `WorldTile` 写入 | `setTileType(string)` / `setTopTileType(TopTileType,bool)` | 方法 | 反射按签名单方法匹配 | 唯一写入口，副作用由游戏内部处理（`PaintTileCommand.cs:177-200`、`218-253`） |

**表 B：桥侧核心结构（.NET 内存与线程归属）**

| 类型 | 字段 / 成员（类型） | 布局 / 容器选型 | 线程与生命周期 |
|---|---|---|---|
| `RequestContext`（`readonly struct`） | `Agent`（`Agent` 引用）、`ScenarioPreset`（`string`）、`PartialIntel`（`bool`）；派生 `AgentId/Role/ClaimedKingdomId/Permissions` | 栈上值类型按值传参，避免每次请求堆分配与中途被改（`RequestContext.cs:10-31`） | 每请求一份，跨 HTTP 线程→调度闭包（`HttpBridge.cs:580-583` 按值捕获） |
| `Agent` | `Id`/`Token`（string，只读）、`Role`（`AgentRole`）、`ClaimedKingdomId`（`long?`，可写）、`Permissions`（`[Flags] Permission`）、`Objectives`（`ObjectiveSet`）、`LastSeenUtc`（`DateTime`） | 引用类型，对象数量 1–8 级；`AgentRegistry` 用 `List<Agent>` 线性扫描 + 常量时间 token 比较 | 启动加载，鉴权时更新 `LastSeenUtc`（`Agent.cs:5-31`；`AgentRegistry.cs:17-53`） |
| `Session` | `Agents`（`AgentRegistry`）、`ScenarioPreset`（string）、`PartialIntel`/`TurnBased`（bool）、`TurnOrder?`、`MessageBus`、`CreatedUtc`（DateTime） | 单例类；构造时若未传 `MessageBus` 用全部 agent id 自动建总线；`turn_based` 无 `TurnOrder` 抛异常（`Session.cs:16-44`） | 插件启动创建一次，进程级（`Session.cs:11-13`） |
| `MessageBus` | `_lock`（object）、`_inboxes`（`Dictionary<string, Queue<Message>>`，每队列初始容量 16、上限 200）、`_seq`（long，总线级单调） | 单粗锁保护；广播扇出除发送者外所有收件箱（`MessageBus.cs:22-47`、`67-127`） | 多请求线程并发访问；不落盘 |
| `Message` | `Seq`（long）、`From`/`To`/`Kind`/`Content`（string）、`SentUtc`（DateTime） | 队列元素引用类型 | 收件箱 drop-oldest（`MessageBus.cs:107-127`、`163-171`） |
| `MainThreadDispatcher` 静态态 | `Queue`（`ConcurrentQueue<PendingAction>`）、`IncomingJobs`（`ConcurrentQueue<PerFrameJob>`）、`ActiveJobs`（`List<PerFrameJob>` 仅主线程）、`JobSlots`（`ConcurrencyGate(32)`）、`LastTick`（int）、`UpdateCount`（long） | 无锁并发队列入口 + 主线程独占列表处理；`PendingAction` 为 `readonly struct`，`PerFrameJob` 为私有类 | 任意线程入队，仅 Unity 主线程 `Tick` 出队/执行（`MainThreadDispatcher.cs:42-91`、`396-470`） |
| `PendingAction`（struct） | `Run`（Action）、`IsAlreadyDone`（Func<bool>）、`OnTimeout`（Action）、`Deadline`（DateTime） | 值类型入队，闭包持有 `TaskCompletionSource` | 排队超 30s 丢弃（`MainThreadDispatcher.cs:451-470`） |
| `AssetCatalog.LibraryView` | `_libField`/`_listField`/`_dictField`/`_getMethod`（FieldInfo/MethodInfo）、`_idFieldByItemType`（`Dictionary<Type,FieldInfo?>`）、`_arbitraryFields`（`Dictionary<TypeFieldKey,FieldInfo?>`）、`LastKnownCount`（int） | 每 `AssetManager` 字段名一个实例，懒解析并缓存；`TypeFieldKey` 为自定义 struct 替代 ValueTuple | 主线程命令使用；缓存跨调用复用（`AssetCatalog.cs:217-332`） |
| `GameRefs` | 4 个 `ConcurrentDictionary<string, Type?/MethodInfo?/FieldInfo?/PropertyInfo?>` | 并发字典，键为 `"FullName.name"`（已知缺陷：不含 flags，`TODOS.md:198-206`） | 主线程与 HTTP 线程共享；失败缓存 null（`GameRefs.cs:27-30`、`34-167`） |
| `ConcurrencyGate` | `_slots`（`SemaphoreSlim(Capacity, Capacity)`）、`Capacity`（int） | 非 `IDisposable` 的有界信号量；`TryEnterAsync`（等待）与 `TryEnter`（0 等待）两种入口 | 同一原语服务准入层(8)与帧任务层(32)（`ConcurrencyGate.cs:26-70`） |
| `CommandRegistry` | `_byName`（`Dictionary<string, ICommand>`，`StringComparer.Ordinal`） | 启动注册、重复名抛异常、`All` 按名排序 | 只读查询，进程级（`CommandRegistry.cs:10-35`） |
| `BridgeConfig` | `Enabled`/`Host`/`Port`/`Token`/`MaxConcurrentRequests`/`SuppressStartupWindow`（`ConfigEntry<T>`） | BepInEx `ConfigFile` 绑定；token 48 字符随机生成（字母表 62 字符、48 随机字节取模） | 文件每 2s 热重载（`enabled`），`max_concurrent_requests` 仅启动读（`BridgeConfig.cs:16-117`；`docs/protocol.md:151-178`） |

### 6.6 关键常量参数表

| 常量 | 值 | 位置 | 作用与理由 |
|---|---|---|---|
| `MainThreadDispatcher.DefaultTimeout` | 30 s | `MainThreadDispatcher.cs:59` | 排队 deadline，超时回收 `MAIN_THREAD_TIMEOUT` |
| `InvokePowerCommand.PulseRunBudget` | 25 s | `InvokePowerCommand.cs:38` | 脉冲软预算，低于调度器 30s 与客户端 35s，提前返回部分聚合 |
| `HttpBridge.CommandBackstop` | 60 s | `HttpBridge.cs:77` | 命令开始后的总兜底（不中断底层线程，只释放槽） |
| `HttpBridge.AdmissionTimeout` | 2 s | `HttpBridge.cs:70` | 准入等待；由 35s 客户端超时 − 30s 排队超时倒推余量 |
| `BridgeConfig.max_concurrent_requests` | 8（1–32） | `BridgeConfig.cs:57-73` | 在途命令上限；上限 32 对齐帧任务上限 |
| `MainThreadDispatcher.MaxActiveJobs` | 32 | `MainThreadDispatcher.cs:69` | 同时注册的 per-frame job 上限 |
| `MainThreadDispatcher.maxPerFrame` | 32 | `MainThreadDispatcher.cs:326` | 每帧最多排空的排队动作数 |
| Python `DEFAULT_TIMEOUT` | 35.0 s | `server/.../client.py:25` | MCP→桥单次 HTTP 超时 |
| `HttpBridge.ReadTimeout` | 35 s | `HttpBridge.cs:56`、`205-206` | 连接读写 `ReceiveTimeout/SendTimeout`（同步 socket 调用） |
| `MaxHeaderBytes` / `MaxBodyBytes` | 16 KiB / 4 MiB | `HttpBridge.cs:78-79` | 手写 HTTP 解析上限 |
| `SaveFileReader.DefaultMaxBytes` | 256 MiB | `SaveFileReader.cs:49` | 存档读取上限，超过拒绝而不分配 |
| `SaveFileReader.ChunkSize` | 81,920 B | `SaveFileReader.cs:51` | 无长度流的分块读缓冲 |
| `MessageBus` 默认可容量 / 每收件箱上限 | 16 / 200 | `MessageBus.cs:27`、`39` | 队列容量与 drop-oldest 上限 |
| `RecvMessagesCommand` 默认/硬上限 | 50 / 500 | `RecvMessagesCommand.cs:19-20` | 单次拉取消息上限 |
| `QueryActorsCommand` 默认/最大 limit | 500 / 5000 | `QueryActorsCommand.cs:19-20` | 分页防止一次倾倒全量演员 |
| `SpawnCommand` count | 1–100 | `SpawnCommand.cs:70-72`、`129-139` | 单次生成数量上限 |
| `PowerDelegateSelector.MinRadius/MaxRadius` | 1 / 50 | `PowerDelegateSelector.cs:27-28` | 笔刷圆半径；上限与游戏 `Brush.getRandom` 一致 |
| `PulsePath.MinPulses/MaxPulses` | 1 / 200 | `PulsePath.cs:13-14` | 脉冲次数；200≈3.3s@60fps |
| `PaintTileCommand` radius | 0–200 | `PaintTileCommand.cs:78-86` | 欧氏圆盘半径 |
| `GenerateWorldCommand` zone | 2–16（每 zone 64 格） | `GenerateWorldCommand.cs:55-71`、`23` | 默认 256×256，最大 1024×1024 |
| `ScreenshotScaler` 默认参数 | 1280 px / JPEG 质量 80 | `ScreenshotScaler.cs:11-17` | 给视觉模型的体积与可读性折中 |
| `MainThreadDispatcher.LastTick` | Unity `Time.frameCount` | `MainThreadDispatcher.cs:51`、`283` | 暴露为 `tick`，非模拟 tick |
| 初始笔刷 | `"circ_5"` | `docs/game-api-notes.md:217` | `Config.current_brush` 默认值；恢复时 null 回退此值（`InvokePowerCommand.cs:422`） |
| 默认存档目录 | `<persistentDataPath>/saves` | `GameSavePaths.cs:43` | 与 `SaveManager.generateMainPath("saves")` 一致（`GameSavePaths.cs:6-7`） |

## 7. 架构范式与解耦机制

本项目是**外部控制面/调试桥**，其范式不是 ECS/Actor 游戏架构，而是“反射适配层 + 命令注册表 + 纯函数策略 + 会话上下文”。可拆为五层：

1. **传输层 `HttpBridge`**：只懂 HTTP 与 JSON，不懂游戏；把请求归一化为 `(name, args, RequestContext)`。认证、准入、回合门、60s 兜底都在这里。上限常量集中在 `HttpBridge.cs:55-85`。
2. **会话层 `Session/`**：`Agent`/`AgentRegistry`（token→agent，常量时间比较）、`Permission` 位掩码、`AgentRole`（God/FactionPlayer/Observer/Narrator，`AgentRole.cs:3-9`）、`TurnOrder`（带锁轮转，`TurnOrder.cs:49-77`）、`MessageBus`（单锁、每代理 ≤200 队列、总线级单调 `seq`、广播扇出到除发送者外所有收件箱、`MessageBus.cs:67-160`）、`SessionLoader`（读 `WorldBoxBridge.agents.json`，缺失/损坏回退 legacy 单令牌 God，`SessionLoader.cs:39-122`）、`Objective/ObjectiveSet`（声明式目标，桥不评分）。
3. **命令层 `Commands/`**：每个命令一个类，`ICommand` 显式声明 `RequiresMainThread`（无默认实现，强迫作者做决定，`ICommand.cs:28-55`），`ArgsSchema` 为 JSON Schema 2020-12，`Description` 直接成为模型可读文档，`ExecuteAsync(args, ctx, ct)`。`CommandRegistry` 简单字典（`CommandRegistry.cs`，35 行）。`Plugin.RegisterCommands` 显式 new 出全部 28 个命令（`Plugin.cs:139-203`）。
4. **策略纯函数层（可链接测试）**：`PowerDelegateSelector`（选择委托与半径的决策矩阵）、`PulsePath`（插值）、`TurnGate`（哪些命令受回合限制）、`UiStateReport`（UI 状态合并）、`SavePathResolver`/`SaveFileReader`/`GameSavePaths`（路径与有界读取）、`ScreenshotScaler`、`ActionPermissions`、`ConcurrencyGate`、`AssetSuggester`、`PowerDelegateFields`。这些文件**零 Unity/BepInEx/Newtonsoft 依赖**，在 net8 测试工程中以 `<Compile Include>` 链接 26 个文件、15 个测试类（`WorldBoxBridge.Tests.csproj:24-52`），使 CI 不需要游戏安装也能测（`docs/development.md:86-88`）。这是本仓库最值得学的工程解耦手段。
5. **反射层 `Reflection/`**：`GameRefs`（类型/方法/字段/属性缓存）、`WorldAccess`（MapBox 与成员读）、`AssetCatalog`（资产库）、`BrushAccess`、`GameUiAccess`（接口 `IGameUiAccess` 为测试缝）、`GameSpeedAccess`、`VersionDetector`。

**避免“系统爆炸”的机制**：

- **三原语 + 发现**：不按资产类型写 ~200 个专用命令，只保留 `invoke_power`（统一 339 个 GodPower）、`spawn`（322 个 ActorAsset）、`paint_tile`（tile/top_tile），加 4 个 `list_*` 运行时发现（`README.md:175`；`docs/command-reference.md:131-145`）。`list_powers` 的 `supports_radius`/`is_toggle` 标志不是硬编码，而是用与 `invoke_power` **同一个** `PowerDelegateSelector` 在 `MinRadius`/`null` 两个探针上推导，避免发现与行为漂移（`ListPowersCommand.cs:74-116`）。
- **统一契约**：库级 `AssetLibrary<T>` 的 `list/dict/get/id`、管理器级 `IEnumerable+Count`，让反射代码不必按类特化（`docs/game-api-notes.md:70-85`、`151-183`）。
- **fail-soft**：`GameRefs` 每次缺失只记一次警告并缓存 null（`GameRefs.cs:34-51`、`115-140`）；AssetCatalog 单个资产反射异常只丢该资产的附加字段，不拖垮整个列表（`ListPowersCommand.cs:69-128`、`AssetCatalog.cs:182-192`）。
- **权限集中在常量**：`ActionPermissions` 把 `PaintTile`/`InvokePower` 定为 `ActionGlobal`、`Spawn` 定为 `ActionFaction | ActionGlobal`，并说明曾因分散在两个文件而漂移（`ActionPermissions.cs:8-38`）。
- **能力自省**：`GET /capabilities` 动态返回每个注册命令的 `name/category/description/requires_main_thread/schema`（`HttpBridge.cs:731-761`），`worldbox_capabilities` 工具把它暴露给 AI（`tools/meta.py:37-48`）。**注意文档与代码不一致**：`docs/protocol.md:130` 称“Python server 启动时消费 capabilities 构造 tools/list”，但 `server.py:25-61` 实际静态注册工具，`__main__.py:75-109` 启动流程也不调用 `/capabilities`（仅 `worldbox_capabilities` 工具按需调用，`meta.py:47-48`），全仓唯一启动相关引用是 `--self-check` 自检。

## 8. 性能优化、并发与 GPU

### 8.1 线程模型与并发边界

| 线程 | 负责 | 锚点 |
|---|---|---|
| .NET 线程池 | HTTP socket 读写、JSON 解析、命令入队、所有不触碰 Unity 的工作（`load_world` 的路径解析与文件读取） | `HttpBridge.cs:196`、`200-231`；`docs/architecture.md:148-154` |
| 专用 accept 线程（`IsBackground=true`） | `TcpListener.AcceptTcpClient()` 循环，每连接 `Task.Run(HandleClientAsync)` | `HttpBridge.cs:146-198` |
| Unity 主线程 | 所有游戏状态读写、所有 `MapBox/World/Actor` 访问、`screenshot`、`PlayerLoop Tick` | `MainThreadDispatcher.cs:280-351`；`docs/architecture.md:125` |
| 日志 | `BepInEx.Logging.ManualLogSource` 线程安全 | `docs/architecture.md:154` |

### 8.2 两层有界并发

- **准入层** `ConcurrencyGate _inFlight`（`SemaphoreSlim`），容量 `max_concurrent_requests` 默认 8，配置范围 1–32（`BridgeConfig.cs:57-73`）；等待 `AdmissionTimeout = 2s`，满则 `503 BUSY` 且不回显 `args`（避免把 4 MB base64 再序列化一遍，`HttpBridge.cs:527-551`）。放在**认证之后、命令之前**：未认证流量不能占槽，慢速读写 socket 不占槽（`docs/architecture.md:135-136`、`TODOS.md:68-71`）。2s 是根据客户端 35s 超时 − 调度器 30s 排队 deadline 倒推的余量（`HttpBridge.cs:58-70`）。
- **帧内层** `MainThreadDispatcher.JobSlots` 容量 32，与每帧最多 32 个动作排空对应（`MainThreadDispatcher.cs:69-84`、`326`）；满则 `DispatcherSaturatedException` → `503 BUSY`（`HttpBridge.cs:659-671`）。理由：`pulses` 运行可持有槽 25s，仅靠准入层会因 60s 兜底放弃任务而失效（`docs/architecture.md:144`；`TODOS.md:72-75`）。
- **60s 兜底**：`HttpBridge.ExecuteCommandAsync` 对两条分支统一 `Task.WhenAny(commandTask, Task.Delay(60s, linkedCts))`，超时抛 `TimeoutException` → 504 `MAIN_THREAD_TIMEOUT`，并观察被放弃任务的异常防 `UnobservedTaskException`（`HttpBridge.cs:615-658`）。`RequiresMainThread=false` 的命令用 `Task.Run` 包一层，避免同步段阻塞 handler 自身（`HttpBridge.cs:598-613`）。
- **主线程方法的使用禁忌**：`RequiresMainThread=true` 只保证 `ExecuteAsync` 的**第一个线程**在主线程；方法内 `await` 的续体由 Unity 的 `UnitySynchronizationContext` 在主线程泵动，但绕开了调度器的排队 deadline 与 `maxPerFrame`（`ICommand.cs:32-54`；`docs/architecture.md:146`）。故所有主线程命令写成同步体返回 `Task.FromResult`，多帧等待统一走 `RunPerFrameOnMainThreadAsync`。

### 8.3 反射与数据路径优化

- 反射结果全缓存：`GameRefs` 用 `ConcurrentDictionary`（`GameRefs.cs:27-30`），`WorldAccess` 用按 `(Type, name)` 缓存并在继承链逐级 `DeclaredOnly` 查找（`WorldAccess.cs:263-307`），方法查找按参数类型精确匹配，避免 `GetMethod(name, flags)` 对重载抛 `AmbiguousMatchException`（`WorldAccess.cs:309-370`；`GameRefs.cs:84-113`）。
- 避免构建委托：`get_tile` 直接读私有 `_units` 枚举，而不是反射创建 `doUnits(Action<Actor>)` 委托（`GetTileCommand.cs:74-96`）。
- 速度当前值读取共享 `GameSpeedAccess`，按当前资产具体类型缓存 `id` 字段（`GameSpeedAccess.cs:50-61`）。
- `AssetCatalog` 按库缓存 `list` 字段与 `get` 方法，首次枚举后记住数量用于预分配（`AssetCatalog.cs:61`、`250`）。
- `list_powers` 的每项逻辑用 try/catch 隔离且只告警一次（`ListPowersCommand.cs:117-128`）。
- **GPU/渲染相关**：除截图外无 GPU 计算。截图 `ScreenCapture.CaptureScreenshotAsTexture()` 后若超 `max_dimension`（默认 1280）则 `RenderTexture.GetTemporary` + `Graphics.Blit`（Bilinear）+ `ReadPixels` 降采样，JPEG 默认质量 80；全 Retina 帧 PNG ~2.8 MB → 1280 px JPEG ~150–250 KB（`ScreenshotCommand.cs:12-23`、`90-150`、`153-182`；`ScreenshotScaler.cs:11-17`）。所有 `Texture2D` 与临时 RT 都在 `finally` 中立即销毁/释放，避免 VRAM/GC 压力（`ScreenshotCommand.cs:140-150`、`177-181`）。读回失败时也 `Destroy(result)` 防原生内存泄漏（`ScreenshotCommand.cs:168-174`）。

### 8.4 已知性能与安全债务（来自 TODOS，均为真实风险）

- 权限/回合门在准入之后，被拒的认证代理可占满槽位（`TODOS.md:174-181`）。
- accept 循环无连接上限，`ReadTimeout` 只作用于同步 socket 调用，而实际走 `NetworkStream.ReadAsync`，半截请求可永久占用 socket+线程池线程（`HttpBridge.cs:520-526`；`TODOS.md:164-173`）。
- 存档读取无 deadline：死网络挂载上的普通文件可永久阻塞线程（`SaveFileReader.cs:38-41`；`TODOS.md:153-163`）。
- `save_world` 仍在主线程阻塞（游戏 `saveWorldToDirectory` 一次完成序列化与写入，`TODOS.md:215-223`）。
- `GameRefs` 缓存键不含 `BindingFlags`，且 `FullName` 对某些构造类型为 null（`TODOS.md:198-206`）。
- 取消可能被误报为 60s 超时（`TODOS.md:207-214`）。
- `paint_tile` 半径 200 的 O(r²) 主线程逐格反射调用无预算（`PaintTileCommand.cs:153-203`）`[推断]`。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档格式与路径

- 游戏原生保存目录：`<persistentDataPath>/saves/saveN`，目录内文件按 `map.wbox`、`map.wbax`、`map.json` 的优先级查找（`Commands/Control/SavePathResolver.cs:18`、`187-202`；`Commands/Control/SavePathResolver.cs:11-15`）。`save_world` 调 `SaveManager.saveWorldToDirectory(resolvedFolder, compress, checkFolder=true)`，返回 `saved/folder/path/compressed`；保存格式与游戏内载入 UI 兼容（`SaveWorldCommand.cs:89-149`；`docs/command-reference.md:77`）。
- `load_world` 接受 `path`（存档文件、存档文件夹或 `saves/` 下名字如 `save1`）或 `bytes_b64`（base64 编码的 zip 字节，两者同时给时 `bytes_b64` 优先，`LoadWorldCommand.cs:93-174`）。最终调 `SaveManager.loadMapFromBytes(byte[])`（`LoadWorldCommand.cs:176-211`）。`bytes_b64` 让外部可以不经磁盘直接灌入存档，是“可编程世界快照”的接口。
- 持久化路径来源：`Application.persistentDataPath` 是主线程专属 Unity API；插件在 `Awake` 采样后存入 `GameSavePaths.Capture`，让 `load_world` 能在 HTTP 线程解析路径（`Plugin.cs:42-46`；`Commands/Control/GameSavePaths.cs`；`docs/game-api-notes.md:344-347`）。

### 9.2 路径安全与有界读取（可迁移的工程实践）

- **路径包含性用解析而非字符串前缀**：`SavePathResolver.ResolveFolder` 对非完全限定名 `Path.GetFullPath(Path.Combine(root, trimmed))` 后 `IsInside`（带尾分隔符的 Ordinal 比较）；刻意不用 `Path.IsPathRooted`（Windows 上 `C:foo` 会误判）。注释记录两轮前缀规则都漏过（`C:/../../etc/passwd` 在 Linux 被当普通文件名），并坦承 `GetFullPath` 是词法的、不跟随 symlink/junction（`SavePathResolver.cs:25-47`、`49-142`）。
- **stat-before-open**：`SaveFileReader.ReadBounded` 先 `new FileInfo(path).Length`；0 字节直接拒绝（FIFO、`/dev/zero`、`/proc` 都报 0，打开会永久阻塞），超过 256 MiB（`DefaultMaxBytes`）拒绝（`SaveFileReader.cs:45-89`）。读完后比较 `stream.Length != declared` 抛 `SaveFileChangedException`（可重试的“撕裂读”，`SaveFileReader.cs:92-102`），映射到 `GAME_REJECTED` 而非 `BAD_ARGS`（`LoadWorldCommand.cs:154-160`）。`maxBytes` 上限 `int.MaxValue` 防止数组负转换（`SaveFileReader.cs:132-142`）。
- 线程归属：路径解析、打开、读取都在 HTTP 线程；只有 `loadMapFromBytes` 编组主线程（`LoadWorldCommand.cs:40-56`、`196-211`）。`save_world` 预检 `Width == 0` 与 `worldLoading == true`（`SaveWorldCommand.cs:89-105`），因为无世界时游戏内部 `World.world.items.diagnostic()` 会 NRE（`docs/game-api-notes.md:318-321`）。`load_world` 缺少对称的 `IsWorldLoading` 预检，列为债务（`TODOS.md:182-187`）。

### 9.3 数据驱动与 Mod

- 资产数据是游戏自身的数据驱动管线；桥**运行时枚举** `AssetManager` 而非硬编码 id，因此 WorldBox 更新或社区 Mod 新增 tile/actor/power 都会自动进入 `list_*` 输出（`ListTilesCommand.cs:22-29`、`tools/discovery.py:20-27`）。
- 配置数据驱动：`WorldBoxBridge.cfg`（BepInEx INI，`enabled` 热重载每 2s，`max_concurrent_requests` 仅启动读一次；`docs/protocol.md:151-178`）；`WorldBoxBridge.agents.json` 定义多智能体场景（`SessionLoader.cs:17-33`），选 JSON 而非 TOML 是因为 Newtonsoft.Json 已在游戏内加载，不增加 BepInEx 需解析的依赖（`SessionLoader.cs:34-36`）。
- 版本/兼容治理：`/health` 与 `/capabilities` 返回 mod 版本、WorldBox 版本、Unity 版本与 `Assembly-CSharp.dll` SHA256（`VersionDetector.cs:44-64`、`HttpBridge.cs:747-754`），用于把 bug 报告精确关联到构建；每日 CI 读取 Steam public 分支 build id 与基线比较，不一致自动开 `wb-update` issue（`docs/compatibility.md:18-19`）。
- **没有**：存档版本迁移、回放/确定性校验、消息总线落盘（`docs/multi-agent.md:191` 明确 v0.3 不落盘；`TODOS.md:243` 提到可选 JSONL 消息日志尚未实现）。`seed` 只暴露不可写。

### 9.4 对自研存档/数据驱动/Mod 的迁移意义

项目在存档与内容扩展上验证了四条可照搬的做法：其一，**存档保持游戏原生格式而非另造格式**——`save_world`/`load_world` 直接调用游戏自己的 `SaveManager`，存档能在游戏内载入菜单显示为 `save1/save2`，外部工具不产生“第二真相”（`SaveWorldCommand.cs:30-36`；`LoadWorldCommand.cs:33-38`）。自研若要做 AI 存档/回放，也应让外部接口复用游戏序列化路径，而不是绕开它写 JSON。其二，**外部接口提供“字节流直接载入”**（`bytes_b64`），使测试、复制世界、跨进程迁移无需先落盘，且响应明确报告 `source=path|bytes_b64` 防止来源误报（`LoadWorldCommand.cs:120-174`、`213-220`）。其三，**内容库（AssetManager）天然就是 Mod 扩展点**：外围只按 id 操作，不枚举固定常量；`list_*` 会过滤以 `$`/`_` 开头的模板与内部占位资产（`AssetCatalog.cs:66-72`），并只输出 JSON 可序列化的基础字段（`194-210`），因此 Mod 新增 tile/actor/power 时对外工具零改动。其四，**安全边界与“有界读取”属于存档接口的一部分**：路径包含性用 `GetFullPath` 判定、拒绝零字节特殊文件与超过 256 MiB 的输入、读取后检测长度变化以识别并发写入造成的截断（`SavePathResolver.cs:49-94`、`SaveFileReader.cs:61-104`）；自研若开放存档导入导出给 AI 或网络，应把这几条当作默认实现而非可选项。另外，`SavePathResolver` 注释坦承 `GetFullPath` 不跟随符号链接（`42-47`），自研若需防 symlink 逃逸，需在目标平台额外实现 realpath 语义。

## 10. 表现层与交互/网络

### 10.1 工具表面（29 个 MCP 工具 / 28 个 C# 命令）

| 类别 | MCP 工具（→ C# 命令名） | 关键参数与返回 | 权限门（`ctx.Require`） | 主线程 |
|---|---|---|---|---|
| Meta | `worldbox_health`（`/health` 走 `health` 命令）、`worldbox_whoami`、`worldbox_session_info`、`worldbox_turn_advance`、`worldbox_objective_status`、`worldbox_capabilities`（直接读注册表，不经命令） | `health`：mod/game/unity 版本、sha256、tick、multi_agent/scenario/agent_count；`session_info`：不泄露 token；`turn_advance`：`{previous,next,forced_by_god}` | 无 / `ReadOwnFaction` 等 | health 视实现（`HealthCommand`）；大部分 true |
| Discovery | `worldbox_list_tiles`、`list_actors`、`list_powers`、`list_speeds` | `{items, count}`，附带字段见 §3.2/§4.2/§6.1；`list_speeds` 多 `current` | 无 | true |
| Action | `worldbox_invoke_power`、`worldbox_spawn`、`worldbox_paint_tile` | `invoke_power(power_id,x,y,radius?,pulses?,x2?,y2?)`；`spawn(entity_id,x,y,count=1,adult=false,spawn_height=6)`；`paint_tile(x,y,tile_id?,top_id?,radius=0)` | `ActionGlobal`；`Spawn` 需 `ActionFaction\|ActionGlobal`；`ActionGlobal` | true |
| Read | `worldbox_get_world_state`、`get_tile(x,y)`、`list_kingdoms(include_wild=false)`、`list_cities(kingdom_id?)`、`query_actors(race?,kingdom_id?,in_rect?,alive=true,limit=500,offset=0)`、`get_ui_state`、`screenshot(max_dimension=1280,format="jpg",quality=80)` | 见 §5.1、§4.2、§10.2；`query_actors` 上限 5000；`screenshot` 返回 MCP image 块 | `ReadOwnFaction`；`screenshot` 需 `ReadAll`；`get_ui_state` 无门 | true |
| Control | `worldbox_pause`、`resume`、`dismiss_window`、`set_speed(speed_id)`、`generate_world(zone_x?,zone_y?)`、`save_world(folder,compress=true)`、`load_world(path?,bytes_b64?)` | `pause` 返回 `previous_paused`；`set_speed` 返回 `multiplier/previous`；`generate/load` 返回 `scheduled` | `AdvanceTime`（pause/resume/set_speed/dismiss_window）；`ControlWorld`（generate/save/load） | `load_world` false，其余 true |
| Bus | `worldbox_send_message(to,content,kind?)`、`worldbox_recv_messages(since_seq=0,max=50)` | 广播 `to="*"` 需 `SendBroadcast`；收件箱上限 200（drop-oldest）；`next_cursor`；`max` 硬上限 500 | `SendMessage`/`RecvMessage` | false |

锚点：`Plugin.cs:153-203`；`docs/command-reference.md:20-92`；`Commands/Action/InvokePowerCommand.cs:70-155`；`SpawnCommand.cs:40-102`；`PaintTileCommand.cs:37-92`；`QueryActorsCommand.cs:19-90`；`GetUiStateCommand.cs:29-66`；`ScreenshotCommand.cs:26-78`；`PauseCommand.cs:41-96`；`SetSpeedCommand.cs:38-68`；`GenerateWorldCommand.cs:39-76`；`SaveWorldCommand.cs:30-67`；`LoadWorldCommand.cs:31-91`；`DismissWindowCommand.cs:21-35`；`SendMessageCommand.cs`/`RecvMessagesCommand.cs:27-62`；`docs/multi-agent.md:115-133`。

### 10.2 UI 层、截图与暂停语义

- UI 层通过 `ScrollWindow` 静态方法读取：`isWindowActive()`、`getCurrentWindow()`（实例 `screen_id` 如 `"welcome"`、`"settings"`、`"kingdom"`、`"quit_game"`），并通过 `hideAllEvent(false)` 关闭所有窗口（`GameUiAccess.cs:42-98`；`tools/read.py:105-118`）。
- 语义分离：`config_paused`（用户/桥写入 `Config.paused`）与 `effective_paused`（模拟实际状态；优先读 `MapBox.isPaused()`，缺失时回退 `config_paused || window_active`）。`UiStateReport` 注释解释为何 coalesce 成 false 是“最坏的错误答案”：代理会一直轮询不会到来的 tick（`UiStateReport.cs:52-67`）。`world_loading` 指示生成/载入中。
- `dismiss_window` 在回合制下对任何持有 `AdvanceTime` 的代理开放（`TurnGate.AlwaysAllowed`，`TurnGate.cs:27-30`），因为它是全局解阻塞而非一步棋。

### 10.3 网络与安全细节

- HTTP 只实现极小子集：连接即关（`Connection: close`）、无 keep-alive、无 chunked、无压缩；请求头上限 16 KiB、体上限 4 MiB（`HttpBridge.cs:32-34`、`78-79`、`813-837`）。
- 为什么手写 TCP HTTP：`System.Net.HttpListener` 在 Unity 2022.3 Mono 下 `Start()`/`IsListening` 显示成功但实际未绑定端口；`new TcpListener(IPAddress.Parse("127.0.0.1"), port)` 同样静默失败，必须用 `IPAddress.Loopback` 常量（`docs/game-api-notes.md:276-289`；`HttpBridge.cs:101-117`）。
- 绑定只允许 `127.0.0.1`/`localhost`/`::1`（`BridgeConfig.AssertLoopbackOnly`，`BridgeConfig.cs:97-107`），`0.0.0.0` 直接拒绝；per-install 48 字符随机 token，首次生成写入 cfg（`BridgeConfig.cs:84-116`）。认证头 `Authorization: Bearer` 优先，兼容旧 `X-WB-Token`；`AgentRegistry.FixedTimeEquals` 常量时间逐字符异或（`AgentRegistry.cs:57-70`）。
- 多智能体网络形态：stdio 下每个代理一个 `uvx worldbox-mcp` 进程并设 `WORLDBOX_MCP_TOKEN`；或 `uvx worldbox-mcp --http --port 8724` 共享一个 MCP server，各客户端用不同 Bearer（`docs/multi-agent.md:86-105`）。Python 客户端还支持按调用传 `token=` 覆盖（为多租户前端预留，`client.py:75-88`、`98-104`）。
- 错误模型：统一 `{ok:false, error:{code,message,command,args,did_you_mean?,exception?}}`；HTTP 状态映射在 `HttpBridge.cs:672-690`（400 UNKNOWN_ASSET/OUT_OF_BOUNDS/BAD_ARGS，403 PERMISSION/DENIED/FACTION_SCOPE，409 TURN_NOT_YOURS，422 GAME_REJECTED，404 UNKNOWN_COMMAND，503 BUSY/DISABLED，504 MAIN_THREAD_TIMEOUT，500 GAME_CRASH）。`ErrorCode.cs:15-37` 定义 14 个常量（含未在文档表列出的 `INTERNAL`）。

### 10.4 Python MCP 服务器与超时链条

- `server.py:25-61` 的 `build_server(settings)` 构造 `MCPServer(name="worldbox-mcp", instructions=...)`，`instructions` 直接教模型“先调 `worldbox_health` 验证桥，再调 `worldbox_capabilities` 发现当前 Mod 构建支持的命令，资产 id 永远从发现工具获取而不要猜”；随后依次 `meta/discovery/action/read/control/bus.register(server, client)`。`server.py:32-34` 特意延迟导入 MCP 框架，让 `--self-check` 快速且无需注册工具即可返回（`__main__.py:95-101`）。
- 工具是薄封装：Pydantic/FastMCP 从 Python 函数签名（如 `x: int, y: int, tile_id: str | None = None`）生成 input schema，`description` 写“何时调用/返回什么/常见错误”；然后 `client.call("paint_tile", {...})` 把可选参数缺席者不放入 args（`tools/action.py:106-128`）。`worldbox_send_message`/`recv_messages` 在 `tools/bus.py`，调用 `send_message`/`recv_messages` 命令。
- 配置发现：`config.py:29-35` 列出 Windows 上 5 个相对路径候选（`SteamLibrary\steamapps\common\worldbox` 等），并遍历所有存在的盘符；非 Windows 查 Steam 常见路径。`load_settings` 顺序为环境变量 `WORLDBOX_MCP_BRIDGE_HOST/PORT/TOKEN` → 解析 `<worldbox>/BepInEx/config/WorldBoxBridge.cfg` 的 `[Bridge]` 段（预剥离 BepInEx 的 `##` 说明行）→ 默认 `127.0.0.1:8723`；**token 永不默认**，找不到直接 `ConfigError` 快速失败，避免运行期 401 风暴（`config.py:1-11`、`65-106`、`155-175`）。另有 `WORLDBOX_MCP_WORLDBOX_DIR`/`WORLDBOX_DIR` 显式指定安装目录，`_is_worldbox_install` 以目录内是否存在 `worldbox.exe`/`worldbox`/`worldbox.x86_64`/`worldbox.app` 判定（`config.py:109-152`）。
- 错误解码：`BridgeClient._request` 对 `ok:true` 返回 `result`（`/health` 特例返回整个信封），否则用 `BridgeErrorEnvelope.from_payload(...).as_bridge_error()` 抛结构化 `BridgeError`；HTTP 超时与连接失败抛 `TransportError`（`client.py:103-129`、`errors.py`）。
- 超时链条的算术（贯穿全项目）：Python 客户端 35s（`client.py:25`）> 桥内 60s 命令兜底（`HttpBridge.cs:77`）> 调度器 30s 排队 deadline（`MainThreadDispatcher.cs:59`）> `pulses` 软预算 25s（`InvokePowerCommand.cs:38`）> 准入等待 2s（`HttpBridge.cs:70`）。注释解释：准入等待若设 5s，则一次真正的主线程超时会在 35s 才返回，客户端会先报“桥不可达”而看不到 `MAIN_THREAD_TIMEOUT`；2s 保留 3s 余量（`HttpBridge.cs:58-70`、`docs/protocol.md:167-171`）。`--http` 模式下 MCP 服务器默认监听 `127.0.0.1:7800`（`__main__.py:45-55`），与桥的 8723 端口不同。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（强烈建议直接采用）

1. **统一资产注册表 + 运行时发现**：`List<T>` 顺序 + `Dictionary<string,T>` 索引 + 统一 `id` + 模板前缀过滤，再暴露 `list_*`/`capabilities` 给工具或控制台。为什么：避免动作 API 随内容爆炸，游戏更新/Mod 新增自动生效；本项目 `AssetCatalog.ListAssets` 与 `list_powers` 标志由同一选择器推导防漂移。落地：`AssetLibrary<T> { List<T> list; Dictionary<string,T> dict; T get(string); }`，`Asset { string id; bool isTemplate() }`。锚点 `docs/game-api-notes.md:70-115`、`AssetCatalog.cs:46-153`、`ListPowersCommand.cs:74-116`。适配代价：低（只需约束内容表结构）。
2. **主线程调度器（PlayerLoop hook + 有界队列 + 双调度原语）**：若目标也是 Unity，直接采用 `MainThreadDispatcher` 形态：把 `Tick` 注入 `PlayerLoop` Update；`ConcurrentQueue<PendingAction>` 每帧最多处理 N=32；排队 deadline 30s（仅排队阶段）；`RunPerFrameOnMainThreadAsync` 用于跨帧“按住/渐变”类操作，并用 `ConcurrencyGate` 限并发 32。为什么：BepInEx 插件 MonoBehaviour 会被销毁的坑在自研 Mod/调试插件同样可能遇到；把帧预算写死避免请求风暴卡帧。落地见 `MainThreadDispatcher.cs:42-471`。适配代价：中（需处理 Unity 版本与 PlayerLoop 结构变化，且严禁在队列里做阻塞 IO）。
3. **反射/脚本控制面分层 + fail-soft**：缓存 `Type/Method/Field/Property`（键含 `BindingFlags` 与参数类型）；缺失记日志一次返回 null；错误分 `UNKNOWN_ASSET/OUT_OF_BOUNDS/BAD_ARGS/GAME_REJECTED/GAME_CRASH/MAIN_THREAD_TIMEOUT/BUSY/...`；`UNKNOWN_ASSET` 带 Levenshtein top-5 `did_you_mean`（`AssetSuggester.cs:12-78`）。为什么：自研游戏做调试/AI 接口或热更新脚本时，符号漂移只禁用单命令。适配代价：低-中。
4. **三原语动作 + 发现先行接口**：`invoke_power(power_id, x, y, radius?, pulses?, ...)` 统一“点击类/笔刷类/开关类”动作，`spawn(entity_id, x, y, count, ...)`，`paint_tile(x, y, tile_id?, top_id?, radius)`；`list_*` 返回合法 id。迁移到自研：游戏内把“神力/指令”也做成带 click/toggle 委托的资产表，外部接口只暴露 3 个动作 + N 个 list。锚点 `InvokePowerCommand.cs:70-155`、`PowerDelegateFields.cs:72-111`、`docs/command-reference.md:131-145`。适配代价：中（需在设计初期统一动作资产模型）。
5. **双层 Tile 模型 + `setTileType` 封装副作用**：`main_type`（地面/水/熔岩/高度分带）+ `top_type`（森林/道路/荒地覆盖层）+ `Height` + 格内 `_units`；所有地形写入走单一方法，内部统一做脏标记、邻接墙重算与统计更新，而不是让调用方拼装字段。自研落地：`WorldTile { TileType ground, TopTile top, short height; List<Actor> units; }`，`SetTile()` 唯一写入口。锚点 `docs/game-api-notes.md:121-145`、`PaintTileCommand.cs:17-20`、`GetTileCommand.cs:70-79`。适配代价：低。
6. **世界状态快照 + 有效暂停/载入中状态分离**：`get_world_state` 同时给 alive 计数与 `map_stats` 终身计数；`get_ui_state` 区分 `config_paused`/`window_active`/`effective_paused`/`world_loading`。自研做调试面板/AI 观察接口时同样应分离“用户意图暂停”与“系统阻塞暂停（弹窗/加载）”。锚点 `GetWorldStateCommand.cs:37-91`、`UiStateReport.cs:52-67`、`GameUiAccess.cs:12-15`。适配代价：低。

### Should（有明确收益）

- **权限位掩码 + `RequestContext` + 纯函数 `TurnGate`**：`[Flags] Permission`（ReadAll/ReadOwnFaction/ActionGlobal/ActionFaction/ControlWorld/AdvanceTime/SendMessage/RecvMessage/SendBroadcast），角色默认映射，`ctx.Require`/`RequireAnyOf`；`TurnGate.IsTurnGated(name, category)` 把“Action/Control 受回合限制，Read/Discovery/Meta/Bus 不受，dismiss_window 例外”单点化。适合自研多 AI 玩家/导演/观众模式。锚点 `Permission.cs:5-60`、`RequestContext.cs:33-67`、`TurnGate.cs:14-45`。代价：低。
- **会话内消息总线（seq 游标 + 有界收件箱）**：单锁、总线级单调 `seq`、`since_seq` 非破坏性拉取、广播 `*` 扇出除发送者、每收件箱 200 drop-oldest。可作 AI 导演与多智能体协作协议。锚点 `MessageBus.cs:27-160`。代价：低。
- **并发准入 + 帧预算 + 软预算部分聚合**：所有外部请求过 `ConcurrencyGate`（2s 等待后 503）；长动作设 25s 软预算，超时/外部状态变化/取消时返回已执行部分计数而非整体失败；改动世界前用对象引用（而非内容比对）判断世界是否被替换。锚点 `HttpBridge.cs:515-551`、`InvokePowerCommand.cs:38`、`497-507`、`556-588`。代价：中。
- **安全文件接口四件套**：路径用 `GetFullPath` 解析后做包含检查；打开前 `stat` 拒绝零字节特殊文件与超大文件；读取后校验长度变化识别撕裂；所有阻塞 IO 放到池线程并设大小上限。锚点 `SavePathResolver.cs:49-142`、`SaveFileReader.cs:61-104`、`LoadWorldCommand.cs:40-56`。代价：低。
- **给 LLM 的截图管道**：`ScreenCapture` → 最长边 1280px 缩放（GPU Blit）→ JPEG q80（默认）或 PNG → base64；返回尺寸/质量元数据并立即销毁纹理。锚点 `ScreenshotCommand.cs:90-182`、`ScreenshotScaler.cs:45-83`。代价：低。
- **会话配置驱动多场景**：`agents.json` 的 `scenario/partial_intel/turn_based/turn_order/agents[{id,token,role,kingdom_claim,objectives}]`，缺文件自动回退 legacy God，解析失败记错并回退而不是崩。锚点 `SessionLoader.cs:39-122`、`docs/multi-agent.md:31-41`。代价：低。

### Nice（可选）

- 每日兼容性监控 + 构建指纹：`Assembly-CSharp.dll` SHA256 写进 `/health`、Steam build id 基线比较自动开 issue（`VersionDetector.cs:44-64`、`docs/compatibility.md:18-20`）。
- 文档单一来源：`scripts/gen-docs.py` 从工具注册表与 C# 源码统计工具数并回写 6 个文件、`--check` 进 CI；避免手写计数漂移（`docs/development.md:127-150`）。
- “链接纯逻辑源文件”的无引擎测试：把零 Unity 依赖的类抽出来，用 `<Compile Include>` 在 net8 测试工程编译，15 类 224 用例不依赖游戏（`WorldBoxBridge.Tests.csproj:24-52`、`docs/development.md:86-88`）。
- 脉冲/拖动语义封装：把“按住鼠标”抽象为 `pulses` + 线性插值 `PulsePath.At`，每次调用前后保存/恢复玩家笔刷选择（`InvokePowerCommand.cs:360-425`）。
- `MapStats` 终身计数：population/kingdomsCreated/citiesCreated 与 alive 并存，方便做世纪尺度统计。

## 12. 避坑、失败教训与未竟之处

### 12.1 十一条“一天一个”的坑（`docs/game-api-notes.md:271-348` 汇总）

| # | 坑 | 现象/后果 | 规避 |
|---|---|---|---|
| 1 | Unity Mono 下 `HttpListener` 静默不绑定 | `IsListening=true` 但 `netstat` 无端口 | 用 `TcpListener` + 手写 HTTP/1.1（`HttpBridge.cs:24-30`） |
| 2 | `new TcpListener(IPAddress.Parse("127.0.0.1"), port)` 同样静默失败 | 无法监听 | 用 `IPAddress.Loopback` 常量/`IPv6Loopback`（`HttpBridge.cs:101-112`） |
| 3 | BepInEx 插件 `MonoBehaviour` 在 `Awake` 后很快被销毁 | `Update` 静默停摆、无异常 | 不用 MonoBehaviour，`PlayerLoop.SetPlayerLoop` 注入；`OnDestroy` 不 dispose（`MainThreadDispatcher.cs:18-28`、`Plugin.cs:108-119`） |
| 4 | `MetaSystemManager` 没有 `getSimpleList()` | `list_kingdoms` 恒 0 而王国明明活着 | 统一 `IEnumerable` + `Count`（`WorldAccess.cs:216-257`） |
| 5 | `System.ValueTuple` 在 Unity Mono/net462 不可靠加载 | `TypeLoadException` 首次 JIT | 自定义 `readonly struct`（`WorldAccess.MapDimensions`、`AssetCatalog.TypeFieldKey`、`HttpBridge.HeaderReadResult`、`PowerDelegateSelector.Choice` 等） |
| 6 | `Type.GetMethod(name, flags)` 遇重载抛 `AmbiguousMatchException` | `Actor.getName`、`WorldTile.setTileType` 等 | 手动枚举 `GetMethods()` 按参数类型匹配（`WorldAccess.cs:309-370`；`GameRefs.cs:84-113`） |
| 7 | 神力有 5 种点击/开关委托 | 只调 `click_action` 漏掉 drops/bombs/brush/toggle | `PowerDelegateSelector` 按游戏优先级与半径选择；`click_special_action` 仍不可驱动；`finger` 读 `player_control.first_pressed_type`，只由真实鼠标按下设置，报 `GAME_REJECTED`（`InvokePowerCommand.cs:389-408`；`docs/game-api-notes.md:308-316`） |
| 8 | 无世界时 `saveWorldToDirectory` 在 `World.world.items.diagnostic()` 内部 NRE | 保存崩溃 | 预检 `Width>0` 且 `!worldLoading`（`SaveWorldCommand.cs:89-105`） |
| 9 | `Application.unityVersion` 报 `2022.3.60f1`，BepInEx 日志实际为 `2022.3.60.6251517` | 版本不一致 | `/health` 原样上报公开串，并另附 DLL SHA256 |
| 10 | 依赖升级在加载期即破坏插件（与游戏代码无关） | 0.3.0–0.3.3：HarmonyX 2.16 拉入 BepInEx 5.4.23 缺的 `MonoMod.Backports` → `Chainloader.Start` 抛 `FileNotFoundException`、`Awake` 未跑；Newtonsoft 13.0.4 多出 `JToken.ToString(Formatting)` 重载 → 游戏内 13.0.2 抛 `MissingMethodException`（`/capabilities`） | 不引未用包；Newtonsoft 钉死游戏版本 13.0.2；改依赖后 `strings WorldBoxBridge.dll | grep -i monomod` 并做一次真实 `/capabilities`；`LogOutput.log` 正常时查 `Player.log`（`docs/game-api-notes.md:326-336`；`docs/compatibility.md:10`） |
| 11 | 主线程 deadline 不中断已开始的动作 | 曾把 `File.ReadAllBytes` 放主线程且接受任意绝对路径，一次 FIFO/字符设备/大文件调用把游戏冻到被杀；`persistentDataPath` 读取也须主线程 | 阻塞 IO 全部留池线程，只编组游戏调用；启动时采样 `persistentDataPath`（`LoadWorldCommand.cs:40-56`；`SaveFileReader.cs:22-41`；`docs/game-api-notes.md:338-347`） |

补充：**笔刷机制**（`docs/game-api-notes.md:203-244`）——笔刷委托在**委托内部**扩展区域，调用方只传被点击格；委托读 `Config.current_brush_data` 并调 `MapBox.loopWithBrush(centerTile, brushData, perTileAction, power)` 遍历 `BrushData.pos` 偏移数组；游戏内委托优先级（`PlayerControl.clickPower`）：`click_power_brush_action` > `click_power_action` > `click_brush_action` > `click_action`；`Config.current_brush` 默认 `"circ_5"`，setter 经 `Brush.get(id)` 填 `current_brush_data`；`Brush.get(int pSize, string pID="circ_")` 会克隆 `circ_1` 为 `circ_N`、设 `size` 并 `brush_library.post_init()` 重建像素网格，所以任意半径 1–50 可用。**未确认点**：`Brush.get(int, string)` 返回什么类型未记录，`BrushAccess` 因此构造 `"circ_<radius>"` 名字而不信任返回资产 id，仅在不一致时每类型告警一次（`BrushAccess.cs:62-109`、`127-168`；`TODOS.md:188-197`）。游戏神力模型**没有强度参数**，风暴靠“按住重复触发”实现；`click_interval` 节流在 `PlayerControl` 而非委托内部，所以桥的 pulses 不受其限制（`docs/game-api-notes.md:237-244`）。

### 12.2 文档与代码不一致 / 坏味道

- `GetTileCommand.cs:26-27` 的 `Description` 声称返回 `kingdom_id, city_id`，但 `ExecuteAsync` 实际只返回 `{x, y, tile_id, top_id, height, actors, actor_count}`（`GetTileCommand.cs:98-109`）；`docs/command-reference.md:59` 与实现一致。
- `docs/architecture.md:127` 不变量写 “`HttpListener` bound to `127.0.0.1`”，实际已改用 `TcpListener`（`HttpBridge.cs:24-30`）。
- `docs/protocol.md:130` 称 Python server 启动时消费 `/capabilities` 构造 `tools/list`，但 `server.py:25-61` 静态注册工具，`__main__.py` 不调用 capabilities；唯一按需入口是 `worldbox_capabilities` 工具。
- `ErrorCode.cs:27` 的 `INTERNAL` 未出现在 `docs/command-reference.md:113-127` 错误表。
- `docs/game-api-notes.md:66` 引用的完整转储 `scratch/AssetManager.cs` 不在仓库内，无法核对 ~150 个字段全集。
- `GetTileCommand.cs` 的 schema 未声明 `required` 但它自己在运行时检查 x/y；`QueryActorsCommand` schema 的 `in_rect` 未标 `additionalProperties:false`（小问题）。

### 12.3 TODO / 未竟功能与“不要照抄”

- **未竟**：`click_special_action` 不可驱动（`README.md:202` 列为 good first contribution）；`kingdom_claim: "auto:N"` 仅停放为 null，从未在载入世界时解析（`SessionLoader.cs:153-172`、`TODOS.md:238-241`）；`FACTION_SCOPE_VIOLATION` 是保留但从不抛出的错误码（`docs/multi-agent.md:151-157`、`249`）；没有 `get_actor(name_or_id)` 与 `terraform(...)`（`TODOS.md:242`）；消息日志未落盘；`load_world` 的 `IsWorldLoading` 预检缺失；`v0.5.0/0.6.0` 未经真机验证。
- **不要照抄清单**：
  1. 把 30s deadline 当“看门狗”——它只在排队阶段生效（`MainThreadDispatcher.cs:30-35`）。
  2. 在主线程 dispatcher 里做任何可能阻塞的 I/O 或锁（gotcha 11；`TODOS.md:53-56`）。
  3. 在 `RequiresMainThread=true` 的命令里 `await`——Unity 同步上下文会把续体送回主线程但绕开调度器预算（`ICommand.cs:32-48`）。
  4. 用 `getSimpleList()` 反射遍历所有管理器；用不带参数类型的 `GetMethod(name, flags)`；在签名/字段/字典键中使用 `System.ValueTuple`。
  5. 信任 `Brush.get(int, string)` 返回对象的 `id`；或假设神力有“强度”参数。
  6. 把 `kingdom_claim` 当写权限边界——它**只过滤读**（`list_cities`/`query_actors` 按 `ctx.CanSeeKingdom` 过滤，`list_kingdoms`/`objective_status` 故意不过滤，`screenshot` 直接要求 `ReadAll`；`docs/multi-agent.md:138-171`；`RequestContext.cs:69-94`）。
  7. 依赖升级后只看 `LogOutput.log` 就宣布兼容（MonoMod/Newtonsoft 事故只在 `Player.log` 可见）；也别用 `HttpListener` 或 `IPAddress.Parse` 绑定本机端口。
  8. 权限/回合门放在准入之后导致被拒者仍占槽（已知债务，别复刻，应把 `ctx.Require` 或至少回合门提到取槽前）。
  9. 对每个资产类型手写一个专用命令（本项目用“3 原语 + 发现”避免了这个问题）。
  10. 让 `save_world` 这类在主线程同步写盘的调用承载外部可控路径（`TODOS.md:215-223`）。

### 12.4 工程流程与失败教训（来自 CLAUDE.md / CHANGELOG / TODOS）

- **“能编译能测试”不等于“能加载”**：0.3.0–0.3.3 四个发布 DLL 根本无法加载，原因是 HarmonyX 2.16 传递依赖 `MonoMod.Backports` 而 BepInEx 5.4.23 不带；同时 Newtonsoft 13.0.4 绑定 `JToken.ToString(Formatting)` 而在游戏内 13.0.2 上抛 `MissingMethodException`。两者在 `LogOutput.log` 中均不可见，只在 Unity `Player.log` 出现（`docs/game-api-notes.md:326-336`；`docs/compatibility.md:10`；`CLAUDE.md` Rules 段）。教训：Mod 依赖必须与实际宿主捆绑版本对齐、升级后做一次真实 `/capabilities` 冒烟。
- **一次“以为的修复”可能造成更大故障**：#68 起初只给主线程分支加了 60s 兜底，而 `load_world`（`RequiresMainThread=false`）在首个 `await` 前同步读完整个文件，于是一个卡死的读会永久占住准入槽，第 8 个就把整个桥拖垮——比不设界更糟；#70 用 `Task.Run` 把线程池分支也纳入兜底（`TODOS.md:22-33`、`HttpBridge.cs:598-613`；`TODOS.md:153-163`）。教训：任何“上限”必须覆盖所有执行路径，否则会把局部故障放大为全局故障。
- **文档/声明不能被信任，要交叉验证**：`TODOS.md:57-63` 记录“`RequiresMainThread=true` 里的 `await` 不会回到主线程”这一错误论断先被写进 #62，后被对抗审阅纠正（Unity 的 `UnitySynchronizationContext` 会把续体送回主线程，但绕开调度器）；`docs/protocol.md:130` 至今仍写着 Python 启动时消费 `/capabilities`，与 `server.py` 静态注册不符；工具数曾手写于 6 个文件并漂移 3 次，才引入 `scripts/gen-docs.py --check` 单一来源（`docs/development.md:127-150`）。教训：接口表面数量、线程归属、跨进程契约都应从代码生成或由测试锁定（本项目把纯逻辑抽成可链接文件即为此）。
- **真机验证不可替代**：`docs/compatibility.md:9` 显示最后一次真机 ✅ 停在 0.4.0；`TODOS.md:44-49`、`115-125` 明确 0.5.0/0.6.0 只有静态证据。标注 🔵 的发布矩阵行比空行更诚实——`docs/compatibility.md:20` 说明该行之所以存在，是 0.3.0–0.3.3 “shipped DLLs that never loaded”不能再被隐藏。自研引入 Unity/Mod 层时，应维护同样的“真机验证状态矩阵”，把未验证版本显式标出。

## 13. 关键源码导读路径

1. `docs/game-api-notes.md:15-36` — WorldBox 单例 `MapBox.instance` / `World` 别名与网格字段布局。
2. `docs/game-api-notes.md:43-115` — `AssetManager` 静态资产库清单、`AssetLibrary<T>` 通用契约、`Asset.id` 与模板过滤。
3. `docs/game-api-notes.md:119-183` — `TileLibrary`/`TileTypeBase` 字段；`CoreSystemManager<T,TData>` 的 `HashSet` 存储与 `IEnumerable` 契约。
4. `docs/game-api-notes.md:187-267` — 动作配方表（paint/spawn/power/pause/speed/generate/save/load/screenshot）、笔刷机制、速度目录。
5. `docs/game-api-notes.md:271-361` — 11 条 gotcha 与“两套注册表”对照表。
6. `mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:42-116` — PlayerLoop 注入与为何不用 MonoBehaviour。
7. `mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:280-351` — 每帧 Tick 顺序、32 动作上限、排队 deadline。
8. `mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:48-189` — MapBox 宽高/种子/管理器读取与 `tiles_map[x,y]` 索引。
9. `mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:216-370` — `IEnumerable` 枚举管理器、`CachedField/Property/Method` 规避重载陷阱。
10. `mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-180` — `ListAssets/ListIds/Resolve/Suggest` 统一资产反射与模板过滤。
11. `mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:157-591` — 神力解析、5 委托选择、笔刷半径设置/恢复、脉冲与拖动、四类停止守护。
12. `mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:45-94` — 委托优先级决策矩阵（纯函数，可链接测试）。
13. `mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:94-253` — 欧氏圆盘逐格 `setTileType`/`setTopTileType`。
14. `mod/src/WorldBoxBridge/Commands/Action/SpawnCommand.cs:104-269` — `spawnNewUnit` 8 参签名匹配与批量生成。
15. `mod/src/WorldBoxBridge/Commands/Read/QueryActorsCommand.cs:92-247` — 全量演员扫描、过滤、分页与迷雾。
16. `mod/src/WorldBoxBridge/Commands/Control/LoadWorldCommand.cs:40-221` — `RequiresMainThread=false` 的线程归属、`bytes_b64`、有界读取与主线程编组。
17. `mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-224` — stat-before-open、256 MiB 上限、撕裂检测。
18. `mod/src/WorldBoxBridge/Http/HttpBridge.cs:496-729` — 准入、回合门、双分支调度、60s 兜底、错误映射与槽归还。
19. `mod/src/WorldBoxBridge/Session/SessionLoader.cs:17-199` — `agents.json` 场景/角色/`kingdom_claim`/objectives 解析与回退。
20. `mod/src/WorldBoxBridge/Commands/Read/ScreenshotCommand.cs:80-182` — 截图、GPU 降采样、纹理销毁与 `ReadAll` 门。
21. `server/src/worldbox_mcp/server.py:25-61` 与 `server/src/worldbox_mcp/client.py:25-129` — MCP 工具注册与 HTTP 客户端/错误解码。
22. `mod/tests/WorldBoxBridge.Tests/WorldBoxBridge.Tests.csproj:24-52` — 26 个纯逻辑源文件链接清单（无游戏测试边界）。

## 14. 局限与未验证项

- **来源性质**：本仓库是外部反射桥，不是 WorldBox 源码。WorldBox 内部模型完全依赖 `docs/game-api-notes.md`（作者自述“非权威文档”，基于 0.51.2、`ilspycmd` 8.2.0、2026-05-16 对 v0.1.1 验证，`docs/game-api-notes.md:3-11`）。笔记引用但仓库中不存在的 `scratch/AssetManager.cs` 无法核对 `AssetManager` 完整字段。
- **本次未覆盖的世界模型**：WorldBox 的模拟 tick 频率与步进顺序；世界生成算法（噪声/侵蚀/水文/气候/群系/资源）；Actor AI（需求/目标/计划/寻路/群体）；文化、宗教、村庄、氏族、经济、贸易、外交、战争、健康、人口增长规则；`Power` 具体 339 个资产的行为；`WorldLaws`/`WorldAgeAsset`/`BiomeLibrary`/`TerraformLibrary`/`BuildingLibrary` 字段；渲染/地图层与 `top_tiles` 具体枚举。这些均**未在本仓库中被记录或反射**，需另行查阅 WorldBox 反编译或社区资料。
- **本文未读部分**：`mod/tests` 15 个测试类的具体用例、`scripts/gen-docs.py` 与安装脚本、`docs/install/*`、`examples/prompts/*` 与 `examples/scenarios/multi-agent/*` 的完整脚本、`server/tests/*` 用例、`transport.py`/`errors.py` 全文、`Session/Agent.cs`/`Objective.cs`/`Session.cs` 全文。未运行任何仓库代码、未联网、未修改仓库。
- **推断项汇总**：`[推断]` 已标注（`MainThreadDispatcher.LastTick` 与模拟推进的非线性、`step_action`/`conway_ticks`/`lava0-3`/`grey_goo` 的环境规则、文化/宗教资产库存在、AI/寻路结构、`paint_tile` 半径 200 的卡顿）。
- **文档与代码不一致**：见 §12.2（`GetTileCommand` 描述、`architecture.md:127` HttpListener、`protocol.md:130` 启动消费 capabilities、`ErrorCode.INTERNAL` 文档缺失）。
- **发布验证状态**：`v0.5.0`/`v0.6.0` 仅静态证据，未在真实游戏运行验证（`docs/compatibility.md:7-8`、`TODOS.md:44-49`）；`main` 比已发布 0.6.0 多 #68/#70 两个功能/修复，0.7.0 未发（`CLAUDE.md` Status 段）。`Brush.get(int, string)` 返回类型、`load_world` 真实载入、`IsWorldLoading` 预检等四项仍待真机确认（`TODOS.md:115-125`）。

## 15. 架构自测：十个必须能回答的问题

说明：本仓库不是 WorldBox 本体，故涉及“游戏内部模拟”的问题只能回答到外部可观测边界，未能观测的部分明确写“未知/未记录”，不臆造。

**Q1. 入口到第一帧模拟的完整调用链？**
BepInEx 链加载器在游戏启动时调用 `Plugin.Awake`（`mod/src/WorldBoxBridge/Plugin.cs:34`）：`MainThreadDispatcher.Bootstrap(Logger)` 把 `WorldBoxBridgeTick` 注入 `PlayerLoop` 的 `Update` 阶段（`Threading/MainThreadDispatcher.cs:94-116`）→ `GameSavePaths.Capture(Application.persistentDataPath)` 采样主线程专属路径（`Commands/Control/GameSavePaths.cs:33-44`）→ `BridgeConfig.Load` 读/建 `WorldBoxBridge.cfg` 并 `AssertLoopbackOnly`（`BridgeConfig.cs:91-107`）→ `VersionDetector.Detect` 计算 `Assembly-CSharp.dll` SHA256（`Reflection/VersionDetector.cs:32-42`）→ 构造 `GameRefs/AssetCatalog/WorldAccess/GameUiAccess/GameSpeedAccess/BrushAccess/PowerDelegateFields`（`Plugin.cs:59-65`）→ 可选写 `Config.disable_startup_window`（`Plugin.cs:66-71`）→ `SessionLoader.Load` 读 `agents.json` 或回退 legacy（`Session/SessionLoader.cs:39-122`）→ `RegisterCommands` 注册 28 命令（`Plugin.cs:139-203`）→ `HttpBridge.Start` 绑定 `TcpListener` 并启动 accept 线程（`Http/HttpBridge.cs:119-162`）。此后每个 Unity 帧由引擎调用 `MainThreadDispatcher.Tick`（`MainThreadDispatcher.cs:280`）。WorldBox 自身的“第一帧模拟”在何时、由哪个游戏方法开始，笔记未记录——桥只在帧循环中旁路注入，游戏世界加载/生成由 `generateNewMap`/`loadMapFromBytes` 经 `SmoothLoader` 异步驱动（`docs/game-api-notes.md:196`、`docs/architecture.md:119`）。

**Q2. 一次 tick/step 的状态变化顺序与系统依赖？**
桥能证明的“tick”有两层：Unity 帧内调度顺序为 ①采样 `LastTick=Time.frameCount` 与 `unityVersion`；②`IncomingJobs` 并入 `ActiveJobs`；③逐个 `ActiveJob.RunStep()`（每帧一次，结束归还 `JobSlots`）；④最多 32 个队列动作按 FIFO 执行，先查完成态与排队 deadline 再运行（`MainThreadDispatcher.cs:280-351`）。`invoke_power` 的 per-frame step 内部顺序为：回合结束检查 → `Config.worldLoading` 与 `tiles_map` 引用检查 → 25s 预算检查 → `PulsePath.At` 取坐标 → `DoPulse`（切笔刷/调委托/恢复笔刷）（`Commands/Action/InvokePowerCommand.cs:477-555`、`360-425`）。WorldBox 自身一帧内系统更新顺序（AI、移动、战斗、王国、环境、渲染）未在仓库记录，[未知]。

**Q3. 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
分两层。**游戏内容层**：资产由游戏 `AssetManager` 的 `AssetLibrary<T>` 管理（`list`/`dict`/`get`），桥的 `list_tiles/list_actors/list_powers/list_speeds` 运行时枚举并过滤 `$`/`_` 模板，因此游戏/Mod 新增 tile、actor、power 无需改桥代码即可被 `list_*` 发现并由 `paint_tile/invoke_power/spawn` 使用（`Reflection/AssetCatalog.cs:46-153`；`docs/game-api-notes.md:45-85`）。建筑、物品、投射物、特效、法术、灾难库存在但桥未暴露专用命令（`docs/game-api-notes.md:55-63`；`TODOS.md:242` 列 `terraform` 为未承诺想法）。**桥工具层**：新增一个对外工具需改四处——C# 命令类（实现 `ICommand`）、`Plugin.RegisterCommands` 注册一行、Python `tools/<category>.py` 里 `@server.tool` 包装、`docs/command-reference.md`；清单见 `docs/development.md` 与 `CLAUDE.md` “Adding a tool touches four places”，且 `scripts/gen-docs.py --check` 会校验计数与清单（`docs/development.md:127-150`）。若是新神力，只需游戏侧注册 `GodPower` 资产并挂上五个委托之一，`invoke_power` 与 `list_powers` 自动覆盖，无需新命令（`Commands/Action/PowerDelegateSelector.cs:45-94`；`ListPowersCommand.cs:74-116`）。

**Q4. 典型智能体从感知到行动/完成任务的完整决策链？**
仓库给出的规范循环是“观察→发现→规划→行动→等待→再观察”，示例脚本 `examples/scenarios/ecology_smoke.py` 落地为八阶段：①`get_world_state` 读宽高/seed/paused/人口/王国城市数与截图存档（`:52-60`）；②`list_tiles/list_actors/list_powers` 发现当前构建的合法 id（`:63-92`）；③用 `paint_tile` 半径 8 造沙地与土壤（`:95-108`）；④`spawn` 生成羊/狼/人类（`:110-128`）；⑤`invoke_power` 触发闪电（`:130-136`）；⑥等待并对比 `tick`/人口变化（`:138-147`）；⑦`query_actors(race=...)`/`list_kingdoms(include_wild=true)` 统计（`:149-158`）；⑧生成总结并保存前/后截图（`:162-169`）。文档层面另有“先 `worldbox_health`、再 `worldbox_capabilities`/`worldbox_whoami`、再 discovery、再 action、再 read”的建议顺序（`docs/command-reference.md:22-30`、`tools/meta.py:24-60`）。多智能体时，感知受 `partial_intel` 过滤（`list_cities`/`query_actors` 按 `ctx.CanSeeKingdom`，`screenshot` 需 `ReadAll`），行动受角色权限位与可选回合 `TurnGate` 约束（`Commands/Read/ListCitiesCommand.cs:76-82`；`Commands/TurnGate.cs:42-44`；`Session/Permission.cs:34-59`）。

**Q5. 实体如何存储、索引、查找、销毁？**
WorldBox：活体演员在 `ActorManager : SimSystemManager<Actor, ActorData>`，王国/城市在 `MetaSystemManager<Kingdom/ City, Data>`；均继承 `CoreSystemManager<TObject,TData>`，底层 `HashSet<TObject>`，实现 `IEnumerable<T>` 与 `Count`（`docs/game-api-notes.md:151-183`）。索引：瓦片二维数组 `tiles_map[x,y]` O(1) 定位；演员持有 `current_tile`，瓦片持有 `_units` 集合（`Reflection/WorldAccess.cs:168-189`；`Commands/Read/GetTileCommand.cs:75-96`）。查找：桥用 `GetSimpleList` 全量快照后线性过滤（`QueryActorsCommand.cs:130-246`；`ListKingdomsCommand.cs:61-92`）。存活/销毁：`Actor.isAlive()`、`Kingdom.isAlive()`、`City.isRekt()` 作为逻辑过滤，桥不调用任何删除/销毁 API；生成通过 `spawnNewUnit`（返回新 `Actor`）；击杀/毁灭由神力（如灾害/种族清除 power）或游戏内部完成（`SpawnCommand.cs:182-217`；`ListCitiesCommand.cs:70-75`；`docs/game-api-notes.md:192`）。是否真从 `HashSet` 移除、何时回收，仓库未记录 [未知]。

**Q6. 寻路/空间查询怎么做、复杂度与缓存？**
寻路：仓库无记录，[未知]。空间查询：瓦片级为数组直接索引 O(1)（`WorldAccess.GetTileAt`，`WorldAccess.cs:168-189`）；格内实体通过 `_units` 直接枚举（`GetTileCommand.cs:75-96`）；全局查询 `query_actors` 为 O(N_actors) 扫描 + 每项多次反射读字段（`asset`、`kingdom`、`current_tile` 及方法 `isAlive`/`getName`），`limit` 默认 500、最大 5000，offset 需扫描并跳过前 offset 个匹配项，因此深分页代价随 offset 线性增长（`QueryActorsCommand.cs:144-246`）。桥侧缓存：`WorldAccess` 按 `(Type, name)` 缓存 `FieldInfo/PropertyInfo/MethodInfo`，`GameRefs` 按字符串并发缓存类型/成员，`AssetCatalog.LibraryView` 按 item 类型缓存字段（`WorldAccess.cs:263-370`；`GameRefs.cs:27-30`；`AssetCatalog.cs:217-332`）。WorldBox 是否有区域/邻接索引未见证据。

**Q7. 世界如何生成、随机性/种子如何管理？**
桥通过 `MapBox.setMapSize(zone_x, zone_y)` + `generateNewMap()` 触发生成，`zone` 每单位 64 格，范围 2–16，默认 4×4=256×256、最大 1024×1024；生成经 `SmoothLoader` 跨多帧异步执行，期间 `Config.worldLoading` 为 true，桥命令只能轮询 `get_world_state`/`get_ui_state` 获知完成（`GenerateWorldCommand.cs:14-24`、`96-147`；`WorldAccess.cs:123-144`）。随机性：世界种子存于 `MapBox.current_world_seed_id`（`int` 静态），`get_world_state` 只读暴露，桥没有任何设置种子的命令（`WorldAccess.cs:101-116`；`GetWorldStateCommand.cs:45`）。生成算法（噪声/地貌/资源）仓库无记录 [未知]。

**Q8. 存档/读档/版本迁移覆盖哪些状态、如何一致？**
存档由游戏 `SaveManager.saveWorldToDirectory(folder, compress, checkFolder)` 写目录（`map.wbox` / `map.wbax` / `map.json` 之一），目录名为游戏内槽位 `save1` 等；桥负责把相对名解析到 `<persistentDataPath>/saves/` 并阻止词法逃逸（`Commands/Control/SaveWorldCommand.cs:89-149`；`Commands/Control/SavePathResolver.cs:18`、`49-94`、`187-202`；`Commands/Control/GameSavePaths.cs:43`）。读档：`path`（文件/文件夹/槽名）或 `bytes_b64`（base64 的 zip 字节），先 `stat` 拒零字节特殊文件与 >256 MiB 文件，再在 HTTP 线程读取并检测长度变化（撕裂读 → `GAME_REJECTED` 可重试），最后在主线程调用 `SaveManager.loadMapFromBytes(byte[])`，加载跨帧异步（`Commands/Control/LoadWorldCommand.cs:93-220`；`SaveFileReader.cs:61-104`）。一致性：`save_world` 预检 `Width>0` 且 `!worldLoading`，否则 `GameRejected`（`SaveWorldCommand.cs:89-105`）；`load_world` 缺 `IsWorldLoading` 预检，列为债务（`TODOS.md:182-187`）；世界替换后 `tiles_map` 数组引用变化会被进行中的 `pulses` 检测为 `world_changed`（`InvokePowerCommand.cs:497-507`）。版本迁移：无任何迁移/格式版本协商代码；存档格式版本与游戏本体绑定 [未知/未实现]。

**Q9. 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
最大瓶颈是 Unity 单主线程：所有游戏状态访问都须在帧内完成。作者手段：①反射结果全缓存（`GameRefs.cs:27-30`、`WorldAccess.cs:263-370`、`AssetCatalog.cs:217-332`）；②主线程队列每帧最多处理 32 个动作、32 个 per-frame job，且 30s 排队 deadline（`MainThreadDispatcher.cs:59`、`69`、`326`）；③准入闸默认 8 个并发、2s 等待，拒绝而非排队（`HttpBridge.cs:527-551`；`BridgeConfig.cs:57-73`）；④`load_world` 把文件读取与路径解析移出主线程（`LoadWorldCommand.cs:40-56`）；⑤截图默认 1280px JPEG，降采样避免 2.8MB PNG 直传模型（`ScreenshotCommand.cs:12-23`、`153-182`）；⑥笔刷半径在委托内部预计算偏移数组而非调用方循环（`docs/game-api-notes.md:207-222`）；⑦`get_tile` 直接枚举 `_units` 不建委托（`GetTileCommand.cs:74-96`）。已知未解瓶颈/债务：accept 循环无连接上限与 `ReadAsync` 无超时、存档读取无 deadline、`save_world` 仍在主线程阻塞、权限/回合门晚于准入、`GameRefs` 缓存键不含 flags、取消可能误报超时（`TODOS.md:141-223`）；[推断] `paint_tile` radius 最大 200 的 O(r²) 主线程反射调用（`PaintTileCommand.cs:153-203`）与 `query_actors` 深分页 O(N) 扫描（`QueryActorsCommand.cs:144-246`）也是可测热点。

**Q10. 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
最小侵入点是**在游戏资产层新增 `GodPower` 资产**：只要它带五个委托之一（`click_action` 返回 `bool(WorldTile,string)`、`click_power_action` 返回 `bool(WorldTile,GodPower)`、brush 变体、或 `toggle_action` 返回 `void(string)`），它就会自动出现在 `list_powers`，`supports_radius`/`is_toggle` 由 `PowerDelegateSelector` 推导，`invoke_power` 按优先级调用，零桥代码改动（`Commands/Action/PowerDelegateFields.cs:72-111`；`PowerDelegateSelector.cs:45-94`；`ListPowersCommand.cs:74-116`；`docs/game-api-notes.md:187-199`）。需要位置/半径/持续效果的玩法直接复用 `radius`（1–50，经 `Config.current_brush` 与 `Brush.get` 克隆）与 `pulses`/`x2,y2`（每帧一次、线性插值拖动）（`InvokePowerCommand.cs:180-234`、`459-590`）。若需要桥当前不支持的语义（如 `click_special_action`、鼠标实时状态、建筑生成、terraform），则需新增 `ICommand` + `Plugin.RegisterCommands` + Python 工具 + 文档四处（`Plugin.cs:139-203`；`docs/development.md`；`README.md:202` 把 `click_special_action` 列为可贡献项）。风险：新委托若依赖 `PlayerControl` 的实时鼠标状态（如 `finger` 读 `first_pressed_type`）会被报 `GAME_REJECTED`（`InvokePowerCommand.cs:389-408`；`docs/game-api-notes.md:314-316`）。
